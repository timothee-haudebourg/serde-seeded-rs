#![allow(dead_code)]

use serde::Deserialize;
use serde_seeded::DeserializeSeeded;
use std::collections::{BTreeMap, HashMap};

pub struct Seed;

pub struct Seeded<T>(pub T);

impl<'de, T> DeserializeSeeded<'de, Seed> for Seeded<T> {
	fn deserialize_seeded<D>(_seed: &Seed, _deserializer: D) -> Result<Self, D::Error>
	where
		D: serde::Deserializer<'de>,
	{
		unimplemented!()
	}
}

pub struct Unseeded;

impl<'de> serde::Deserialize<'de> for Unseeded {
	fn deserialize<D>(_deserializer: D) -> Result<Self, D::Error>
	where
		D: serde::Deserializer<'de>,
	{
		unimplemented!()
	}
}

#[derive(DeserializeSeeded)]
#[seeded(de(seed(Seed)))]
pub struct Unit;

#[derive(DeserializeSeeded)]
#[seeded(de(seed(Seed)))]
pub struct Newtype(Seeded<u32>);

#[derive(DeserializeSeeded)]
#[seeded(de(seed(Seed)))]
pub struct Tuple(Seeded<u32>, Seeded<bool>);

#[derive(DeserializeSeeded)]
#[seeded(de(seed(Seed)))]
pub struct Struct {
	foo: Seeded<bool>,
	bar: Seeded<u32>,
	#[seeded(with = "serde_seeded::unseeded")]
	unseeded: Unseeded,
	#[seeded(with_unseeded = "Unseeded")]
	unseeded_with: Unseeded,
	#[seeded(with = "serde_seeded::unseeded_btreemap_key")]
	btreemap: BTreeMap<u32, bool>,
	#[seeded(with = "serde_seeded::unseeded_hashmap_key")]
	hashmap: HashMap<u32, bool>,
}

#[derive(DeserializeSeeded)]
#[seeded(de(seed(Seed)))]
pub enum Bar {
	Unit,
	Newtype(Seeded<u32>),
	Tuple(Seeded<u32>, Seeded<bool>),
	Struct { foo: Seeded<u32>, bar: Seeded<bool> },
}
