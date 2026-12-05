//! Fixed-width serialisation of raw sensor samples.
//!
//! `postcard` encodes `i16` as a varint of up to three bytes, which would let
//! a full `ImuPacket` exceed the 170 B payload cap. Samples are therefore sent
//! as little-endian `i16`, two bytes each: `[len][c0 c1 …][c0 c1 …]…`.

use core::fmt;
use core::marker::PhantomData;

use heapless::Vec;
use serde::de::{self, Deserialize, Deserializer, SeqAccess, Visitor};
use serde::ser::{Serialize, SerializeSeq, SerializeTuple, Serializer};

struct Sample<const C: usize>([i16; C]);

impl<const C: usize> Serialize for Sample<C> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut tuple = serializer.serialize_tuple(C * 2)?;
        for value in self.0 {
            for byte in value.to_le_bytes() {
                tuple.serialize_element(&byte)?;
            }
        }
        tuple.end()
    }
}

struct SampleVisitor<const C: usize>;

impl<'de, const C: usize> Visitor<'de> for SampleVisitor<C> {
    type Value = Sample<C>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a fixed-width sensor sample")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
        let mut out = [0i16; C];
        for value in &mut out {
            let lo: u8 = seq
                .next_element()?
                .ok_or_else(|| de::Error::custom("short sample"))?;
            let hi: u8 = seq
                .next_element()?
                .ok_or_else(|| de::Error::custom("short sample"))?;
            *value = i16::from_le_bytes([lo, hi]);
        }
        Ok(Sample(out))
    }
}

impl<'de, const C: usize> Deserialize<'de> for Sample<C> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_tuple(C * 2, SampleVisitor::<C>)
    }
}

pub(crate) fn serialize<S: Serializer, const C: usize, const N: usize>(
    samples: &Vec<[i16; C], N>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    let mut seq = serializer.serialize_seq(Some(samples.len()))?;
    for sample in samples {
        seq.serialize_element(&Sample(*sample))?;
    }
    seq.end()
}

struct SamplesVisitor<const C: usize, const N: usize>(PhantomData<[i16; C]>);

impl<'de, const C: usize, const N: usize> Visitor<'de> for SamplesVisitor<C, N> {
    type Value = Vec<[i16; C], N>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "at most {N} sensor samples")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
        let mut out = Vec::new();
        while let Some(Sample(sample)) = seq.next_element::<Sample<C>>()? {
            out.push(sample)
                .map_err(|_| de::Error::custom("too many samples"))?;
        }
        Ok(out)
    }
}

pub(crate) fn deserialize<'de, D: Deserializer<'de>, const C: usize, const N: usize>(
    deserializer: D,
) -> Result<Vec<[i16; C], N>, D::Error> {
    deserializer.deserialize_seq(SamplesVisitor::<C, N>(PhantomData))
}

#[cfg(test)]
mod tests {
    use heapless::Vec;
    use serde::{Deserialize, Serialize};

    #[derive(Serialize, Deserialize, Debug, PartialEq)]
    struct Wrap<const N: usize>(#[serde(with = "super")] Vec<[i16; 3], N>);

    #[test]
    fn uses_two_bytes_per_value() {
        let mut samples: Vec<[i16; 3], 4> = Vec::new();
        samples.push([i16::MIN, -1, i16::MAX]).unwrap();
        let mut buf = [0u8; 32];
        let bytes = postcard::to_slice(&Wrap(samples.clone()), &mut buf).unwrap();
        assert_eq!(bytes, [1, 0x00, 0x80, 0xFF, 0xFF, 0xFF, 0x7F]);
        let back: Wrap<4> = postcard::from_bytes(bytes).unwrap();
        assert_eq!(back.0, samples);
    }

    #[test]
    fn rejects_too_many_and_truncated_samples() {
        let two = [2u8, 1, 0, 2, 0, 3, 0, 1, 0, 2, 0, 3, 0];
        assert!(postcard::from_bytes::<Wrap<1>>(&two).is_err());
        assert!(postcard::from_bytes::<Wrap<4>>(&two[..6]).is_err());
    }

    /// Exercises the error paths that `postcard` never takes: a self-describing
    /// source that ends in the middle of a sample.
    #[test]
    fn short_and_wrong_sources_are_rejected() {
        use serde::Deserialize as _;
        use serde::de::IntoDeserializer;
        use serde::de::value::{Error, SeqDeserializer};

        for len in [0usize, 1, 5] {
            let bytes = std::vec![0u8; len];
            let source: SeqDeserializer<_, Error> = SeqDeserializer::new(bytes.into_iter());
            assert!(super::Sample::<3>::deserialize(source).is_err());
        }
        let source: serde::de::value::U8Deserializer<Error> = 1u8.into_deserializer();
        assert!(super::Sample::<3>::deserialize(source).is_err());
        let source: serde::de::value::U8Deserializer<Error> = 1u8.into_deserializer();
        assert!(super::deserialize::<_, 3, 4>(source).is_err());
    }
}
