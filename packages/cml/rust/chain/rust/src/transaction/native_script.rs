//! Native scripts nest as deep as a transaction has room for, so they are read,
//! written, copied and dropped on an explicit stack instead of the call stack.
use super::cbor_encodings::*;
use super::*;
use cbor_event::de::Deserializer;
use cbor_event::se::Serializer;
use cbor_event::{LenSz, Special, Type};
use cml_core::error::*;
use cml_core::serialization::*;
use cml_core::Int;
use std::convert::TryFrom;
use std::io::{BufRead, Seek, SeekFrom, Write};

impl NativeScript {
    fn children(&self) -> Option<&Vec<NativeScript>> {
        match self {
            Self::ScriptAll(all) => Some(&all.native_scripts),
            Self::ScriptAny(any) => Some(&any.native_scripts),
            Self::ScriptNOfK(n_of_k) => Some(&n_of_k.native_scripts),
            _ => None,
        }
    }

    fn children_mut(&mut self) -> Option<&mut Vec<NativeScript>> {
        match self {
            Self::ScriptAll(all) => Some(&mut all.native_scripts),
            Self::ScriptAny(any) => Some(&mut any.native_scripts),
            Self::ScriptNOfK(n_of_k) => Some(&mut n_of_k.native_scripts),
            _ => None,
        }
    }

    /// Yields this script and every script inside it in encoding order. A script
    /// that holds a list comes twice: before the list, and with `true` after it.
    pub(crate) fn walk(&self) -> Walk<'_> {
        Walk {
            root: Some(self),
            open: Vec::new(),
        }
    }
}

pub(crate) struct Walk<'a> {
    root: Option<&'a NativeScript>,
    open: Vec<(&'a NativeScript, std::slice::Iter<'a, NativeScript>)>,
}

impl<'a> Iterator for Walk<'a> {
    type Item = (&'a NativeScript, bool);

    fn next(&mut self) -> Option<Self::Item> {
        let next = self.root.take().or_else(|| self.open.last_mut()?.1.next());
        let Some(script) = next else {
            return self.open.pop().map(|(script, _)| (script, true));
        };
        if let Some(children) = script.children() {
            self.open.push((script, children.iter()));
        }
        Some((script, false))
    }
}

impl Clone for NativeScript {
    fn clone(&self) -> Self {
        let mut open: Vec<Self> = Vec::new();
        for (script, listed) in self.walk() {
            let copy = match script {
                _ if listed => open.pop().expect("opened before its list"),
                Self::ScriptPubkey(script) => Self::ScriptPubkey(script.clone()),
                Self::ScriptInvalidBefore(script) => Self::ScriptInvalidBefore(script.clone()),
                Self::ScriptInvalidHereafter(script) => {
                    Self::ScriptInvalidHereafter(script.clone())
                }
                Self::ScriptAll(ScriptAll { encodings, .. }) => Self::ScriptAll(ScriptAll {
                    native_scripts: Vec::new(),
                    encodings: encodings.clone(),
                }),
                Self::ScriptAny(ScriptAny { encodings, .. }) => Self::ScriptAny(ScriptAny {
                    native_scripts: Vec::new(),
                    encodings: encodings.clone(),
                }),
                Self::ScriptNOfK(ScriptNOfK { n, encodings, .. }) => Self::ScriptNOfK(ScriptNOfK {
                    n: *n,
                    native_scripts: Vec::new(),
                    encodings: encodings.clone(),
                }),
            };
            if !listed && script.children().is_some() {
                open.push(copy);
            } else if let Some(children) = open.last_mut().and_then(Self::children_mut) {
                children.push(copy);
            } else {
                return copy;
            }
        }
        unreachable!("the walk ends with the script it started from")
    }
}

impl Serialize for NativeScript {
    fn serialize<'se, W: Write>(
        &self,
        serializer: &'se mut Serializer<W>,
        force_canonical: bool,
    ) -> cbor_event::Result<&'se mut Serializer<W>> {
        for (script, listed) in self.walk() {
            let (tag, encs, n) = match script {
                Self::ScriptPubkey(script) => {
                    script.serialize(serializer, force_canonical)?;
                    continue;
                }
                Self::ScriptInvalidBefore(script) => {
                    script.serialize(serializer, force_canonical)?;
                    continue;
                }
                Self::ScriptInvalidHereafter(script) => {
                    script.serialize(serializer, force_canonical)?;
                    continue;
                }
                Self::ScriptAll(all) => (1, all.encodings.clone().unwrap_or_default(), None),
                Self::ScriptAny(any) => (2, any.encodings.clone().unwrap_or_default(), None),
                Self::ScriptNOfK(ScriptNOfK { n, encodings, .. }) => {
                    let encs = encodings.clone().unwrap_or_default();
                    let list_encs = ScriptAllEncoding {
                        len_encoding: encs.len_encoding,
                        tag_encoding: encs.tag_encoding,
                        native_scripts_encoding: encs.native_scripts_encoding,
                    };
                    (3, list_encs, Some((*n, encs.n_encoding)))
                }
            };
            if listed {
                encs.native_scripts_encoding
                    .end(serializer, force_canonical)?;
                encs.len_encoding.end(serializer, force_canonical)?;
                continue;
            }
            let len = if n.is_some() { 3 } else { 2 };
            serializer.write_array_sz(encs.len_encoding.to_len_sz(len, force_canonical))?;
            let tag_sz = fit_sz(tag, encs.tag_encoding, force_canonical);
            serializer.write_unsigned_integer_sz(tag, tag_sz)?;
            if let Some((n, encoding)) = n {
                let value = if n < 0 { !n } else { n } as u64;
                let sz = fit_sz(value, encoding, force_canonical);
                if n < 0 {
                    serializer.write_negative_integer_sz(n.into(), sz)?;
                } else {
                    serializer.write_unsigned_integer_sz(value, sz)?;
                }
            }
            let scripts = script.children().map_or(0, Vec::len) as u64;
            serializer.write_array_sz(
                encs.native_scripts_encoding
                    .to_len_sz(scripts, force_canonical),
            )?;
        }
        Ok(serializer)
    }
}

/// Tells whether the array of length `len` ends after `read` elements, consuming its break.
fn ends<R: BufRead + Seek>(
    raw: &mut Deserializer<R>,
    len: LenSz,
    read: usize,
) -> Result<bool, DeserializeError> {
    match len {
        LenSz::Len(n, _) => Ok(read as u64 == n),
        LenSz::Indefinite if raw.cbor_type()? != Type::Special => Ok(false),
        LenSz::Indefinite => match raw.special()? {
            Special::Break => Ok(true),
            _ => Err(DeserializeFailure::EndingBreakMissing.into()),
        },
    }
}

impl NativeScript {
    /// Reads a script up to its list, returned with the lengths of the script and the
    /// list, or a whole script if it holds no list.
    fn deserialize_start<R: BufRead + Seek>(
        raw: &mut Deserializer<R>,
    ) -> Result<(Self, Option<(LenSz, LenSz)>), DeserializeError> {
        let start = raw.as_mut_ref().stream_position().unwrap();
        let len = raw.array_sz()?;
        let (tag, tag_encoding) = raw.unsigned_integer_sz()?;
        if !(1..=3).contains(&tag) {
            raw.as_mut_ref().seek(SeekFrom::Start(start)).unwrap();
            let script = match tag {
                0 => Self::ScriptPubkey(ScriptPubkey::deserialize(raw)?),
                4 => Self::ScriptInvalidBefore(ScriptInvalidBefore::deserialize(raw)?),
                5 => Self::ScriptInvalidHereafter(ScriptInvalidHereafter::deserialize(raw)?),
                _ => return Err(DeserializeFailure::NoVariantMatched.into()),
            };
            return Ok((script, None));
        }
        let mut read_len = CBORReadLen::new(len);
        read_len.read_elems(if tag == 3 { 3 } else { 2 })?;
        read_len.finish()?;
        let n = if tag == 3 {
            Some(Int::deserialize(raw)?)
        } else {
            None
        };
        let scripts_len = raw.array_sz()?;
        let native_scripts = Vec::new();
        let encodings = ScriptAllEncoding {
            len_encoding: len.into(),
            tag_encoding: Some(tag_encoding),
            native_scripts_encoding: scripts_len.into(),
        };
        let script = match n {
            Some(n) => Self::ScriptNOfK(ScriptNOfK {
                n: i64::try_from(i128::from(&n))
                    .map_err(|e| DeserializeFailure::InvalidStructure(Box::new(e)))?,
                native_scripts,
                encodings: Some(ScriptNOfKEncoding {
                    len_encoding: encodings.len_encoding,
                    tag_encoding: encodings.tag_encoding,
                    n_encoding: *n.encoding(),
                    native_scripts_encoding: encodings.native_scripts_encoding,
                }),
            }),
            None if tag == 1 => Self::ScriptAll(ScriptAll {
                native_scripts,
                encodings: Some(encodings),
            }),
            None => Self::ScriptAny(ScriptAny {
                native_scripts,
                encodings: Some(encodings),
            }),
        };
        Ok((script, Some((len, scripts_len))))
    }
}

impl Deserialize for NativeScript {
    fn deserialize<R: BufRead + Seek>(raw: &mut Deserializer<R>) -> Result<Self, DeserializeError> {
        (|| -> Result<_, DeserializeError> {
            let mut open: Vec<(Self, LenSz, LenSz)> = Vec::new();
            loop {
                let mut read = match Self::deserialize_start(raw)? {
                    (script, None) => Some(script),
                    (script, Some((len, scripts_len))) => {
                        open.push((script, len, scripts_len));
                        None
                    }
                };
                loop {
                    if let Some(script) = read {
                        match open
                            .last_mut()
                            .and_then(|(parent, ..)| parent.children_mut())
                        {
                            Some(scripts) => scripts.push(script),
                            None => return Ok(script),
                        }
                    }
                    let (parent, len, scripts_len) = open.last().expect("a list is being read");
                    if !ends(raw, *scripts_len, parent.children().map_or(0, Vec::len))? {
                        break;
                    }
                    if *len == LenSz::Indefinite && !ends(raw, *len, 0)? {
                        return Err(DeserializeFailure::EndingBreakMissing.into());
                    }
                    read = open.pop().map(|(script, ..)| script);
                }
            }
        })()
        .map_err(|e| e.annotate("NativeScript"))
    }
}

macro_rules! impl_script_with_list {
    ($($script:ident),*) => {$(
        impl Serialize for $script {
            fn serialize<'se, W: Write>(
                &self,
                serializer: &'se mut Serializer<W>,
                force_canonical: bool,
            ) -> cbor_event::Result<&'se mut Serializer<W>> {
                NativeScript::$script(self.clone()).serialize(serializer, force_canonical)
            }
        }

        impl Deserialize for $script {
            fn deserialize<R: BufRead + Seek>(
                raw: &mut Deserializer<R>,
            ) -> Result<Self, DeserializeError> {
                match NativeScript::deserialize(raw)? {
                    NativeScript::$script(script) => Ok(script),
                    _ => Err(DeserializeError::new(
                        stringify!($script),
                        DeserializeFailure::NoVariantMatched,
                    )),
                }
            }
        }

        impl Drop for $script {
            fn drop(&mut self) {
                let mut pending = std::mem::take(&mut self.native_scripts);
                while let Some(mut script) = pending.pop() {
                    if let Some(scripts) = script.children_mut() {
                        pending.append(scripts);
                    }
                }
            }
        }
    )*};
}

impl_script_with_list!(ScriptAll, ScriptAny, ScriptNOfK);
