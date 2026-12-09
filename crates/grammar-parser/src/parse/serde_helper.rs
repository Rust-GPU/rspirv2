use serde::de;
use serde::de::Error;
use std::borrow::Cow;
use std::fmt;

pub fn num_or_hex<'de, D: de::Deserializer<'de>>(d: D) -> Result<u32, D::Error> {
    struct NumOrStr;

    impl de::Visitor<'_> for NumOrStr {
        type Value = u32;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(formatter, "either a number or a hex string")
        }

        fn visit_u64<E: de::Error>(self, value: u64) -> Result<Self::Value, E> {
            value
                .try_into()
                .map_err(|_e| de::Error::invalid_value(de::Unexpected::Unsigned(value), &self))
        }

        fn visit_str<E: de::Error>(self, value: &str) -> Result<Self::Value, E> {
            u32::from_str_radix(&value[2..], 16)
                .map_err(|_e| de::Error::invalid_value(de::Unexpected::Str(value), &self))
        }
    }

    d.deserialize_any(NumOrStr)
}

pub fn version_none_str_to_none<'de, D: de::Deserializer<'de>>(
    d: D,
) -> Result<Option<Cow<'de, str>>, D::Error> {
    struct VersionNone;

    impl<'de> de::Visitor<'de> for VersionNone {
        type Value = Option<Cow<'de, str>>;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(formatter, "a string representing the spirv version")
        }

        fn visit_borrowed_str<E>(self, v: &'de str) -> Result<Self::Value, E>
        where
            E: Error,
        {
            if v == "None" {
                Ok(None)
            } else {
                Ok(Some(Cow::Borrowed(v)))
            }
        }
    }

    d.deserialize_str(VersionNone)
}
