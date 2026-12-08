use super::geometry::{Corner, Side};
use crate::{asset, game::world::block};
use base::collections::indexmap::FxIndexMap;
use compact_str::CompactString;
use enum_map::{Enum, EnumMap};
use nalgebra::Vector3;
use rustc_hash::FxHashMap;
use serde::Deserialize;
use std::{collections::hash_map::Entry, sync::LazyLock};

pub(super) struct Definition {
    has_flat_icon: bool,
    corner_deltas: EnumMap<Option<Side>, Box<[EnumMap<Corner, Vector3<u8>>]>>,
}

impl From<Config> for Definition {
    fn from(
        Config {
            has_flat_icon,
            side_corner_deltas,
            internal_corner_deltas,
        }: Config,
    ) -> Self {
        let corner_deltas = Enum::variants()
            .zip(
                side_corner_deltas
                    .into_values()
                    .chain([internal_corner_deltas]),
            )
            .collect();
        Self {
            has_flat_icon,
            corner_deltas,
        }
    }
}

#[derive(Clone, Deserialize)]
struct Config {
    has_flat_icon: bool,
    side_corner_deltas: EnumMap<Side, Box<[EnumMap<Corner, Vector3<u8>>]>>,
    internal_corner_deltas: Box<[EnumMap<Corner, Vector3<u8>>]>,
}

pub(super) static DEFINITIONS: LazyLock<FxIndexMap<CompactString, Definition>> =
    LazyLock::new(|| {
        CONFIGS
            .iter()
            .map(|(name, config)| (name.clone(), config.clone().into()))
            .collect()
    });

static CONFIGS: LazyLock<FxHashMap<CompactString, Config>> = LazyLock::new(|| {
    let mut configs = FxHashMap::default();

    for (path, config) in &*asset::CONFIGS {
        let Ok(path) = path.strip_prefix("models") else {
            continue;
        };

        let name = path
            .file_stem()
            .unwrap()
            .to_str()
            .unwrap_or_else(|| panic!("{} must have a valid UTF-8 stem", path.display()))
            .into();

        match configs.entry(name) {
            Entry::Occupied(entry) => {
                let name = entry.key();
                panic!("`{name}` model is defined multiple times");
            }
            Entry::Vacant(entry) => {
                let name = entry.key();
                let config = config
                    .clone()
                    .try_into()
                    .unwrap_or_else(|e| panic!("interpret `{name}` model config: {e}"));
                entry.insert(config);
            }
        }
    }

    assert!(
        configs.contains_key(block::Definition::DEFAULT_MODEL_NAME),
        "`{}` model must be configured",
        block::Definition::DEFAULT_MODEL_NAME,
    );

    configs
});
