// data/wrapper.rs

use std::{fmt::Debug, marker::PhantomData};

use redb::{TypeName, Value};
use serde::{Serialize, de::DeserializeOwned};

pub trait StoredName {
    const NAME: &'static str;
}

#[derive(Debug)]
pub struct LegacyBincode<T>(PhantomData<T>);

impl<T> Value for LegacyBincode<T>
where
    T: Debug + Serialize + DeserializeOwned + StoredName,
{
    type SelfType<'a>
        = T
    where
        Self: 'a;
    type AsBytes<'a>
        = Vec<u8>
    where
        Self: 'a;

    fn from_bytes<'a>(data: &'a [u8]) -> Self::SelfType<'a>
    where
        Self: 'a,
    {
        let (dec, _) = bincode::serde::decode_from_slice(data, bincode::config::standard())
            .expect("failed to deserialize legacy value");
        dec
    }

    fn as_bytes<'a, 'b: 'a>(value: &'a Self::SelfType<'b>) -> Self::AsBytes<'a>
    where
        Self: 'b,
    {
        bincode::serde::encode_to_vec(value, bincode::config::standard())
            .expect("failed to serialize legacy value")
    }

    fn type_name() -> TypeName {
        TypeName::new(T::NAME)
    }

    fn fixed_width() -> Option<usize> {
        None
    }
}

#[derive(Debug)]
pub struct Bincode<T>(PhantomData<T>);

impl<T> Value for Bincode<T>
where
    T: Debug + Serialize + DeserializeOwned,
{
    type SelfType<'a>
        = T
    where
        Self: 'a;
    type AsBytes<'a>
        = Vec<u8>
    where
        Self: 'a;

    fn from_bytes<'a>(data: &'a [u8]) -> Self::SelfType<'a>
    where
        Self: 'a,
    {
        let (dec, _) = bincode::serde::decode_from_slice(data, bincode::config::standard())
            .expect("failed to deserialize value");
        dec
    }

    fn as_bytes<'a, 'b: 'a>(value: &'a Self::SelfType<'b>) -> Self::AsBytes<'a>
    where
        Self: 'b,
    {
        bincode::serde::encode_to_vec(value, bincode::config::standard())
            .expect("failed to serialize value")
    }

    fn type_name() -> redb::TypeName {
        TypeName::new("bincode")
    }

    fn fixed_width() -> Option<usize> {
        None
    }
}
