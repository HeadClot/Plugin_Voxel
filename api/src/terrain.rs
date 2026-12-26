//! A `VoxelTerrainComponent` as others use it: what shape and size the world
//! is, what made it and how it pulls. The component is the voxel plugin's
//! (`voxel_component`); only the types others have to name are here.

/// Overall form of a voxel world.
#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    pulsar_reflection::Reflectable,
)]
pub enum VoxelWorldShape {
    /// A planet centred on the entity origin (`planet_radius`).
    Sphere,
    /// A square plane of `plane_size` metres centred on the entity origin.
    #[default]
    Plane,
    /// A plane without edges within reach (about 13 400 km across).
    InfinitePlane,
}

/// What a voxel world's ground looks and collides like.
#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    pulsar_reflection::Reflectable,
)]
pub enum VoxelSurface {
    /// Blocks: each voxel is solid or air.
    #[default]
    Blocks,
    /// Smooth ground: each voxel corner keeps its distance to the surface.
    Smooth,
}

/// The air of a voxel world (`VoxelTerrainComponent::air`): the sky the
/// level shows, its light on the ground and the haze in the distance.
#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    pulsar_reflection::Reflectable,
)]
pub enum VoxelAir {
    /// The entity's `AtmosphereComponent` as authored, every property.
    #[default]
    Custom,
    /// No air (a moon, an asteroid): a black sky and only the sun's light.
    None,
    /// Earth's air: a blue sky.
    Earthlike,
    /// Thin dusty air (Mars): a pale butterscotch sky, blue sunsets.
    Thin,
    /// Thick hazy air (Titan): a deep, murky sky.
    Dense,
}

impl VoxelAir {
    /// Names of the presets, as scripts give them.
    pub const NAMES: [&'static str; 5] = ["custom", "none", "earthlike", "thin", "dense"];

    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name.to_ascii_lowercase().as_str() {
            "custom" => Self::Custom,
            "none" => Self::None,
            "earthlike" | "earth" => Self::Earthlike,
            "thin" | "mars" => Self::Thin,
            "dense" | "titan" => Self::Dense,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        Self::NAMES[self as usize]
    }
}

pulsar_world_registry::component_api! {
    /// The voxel worlds of a level, one object at a time.
    pub struct VoxelTerrain for "VoxelTerrainComponent" {
        /// Switched off it is neither drawn nor solid.
        pub enabled: bool,
        pub shape: VoxelWorldShape,
        /// Metres, before the object's scale (sphere worlds).
        pub planet_radius: f64,
        /// The edge of a base voxel, metres.
        pub voxel_size: f64,
        pub surface: VoxelSurface,
        pub seed: u64,
        /// The pull at the ground, m/s². 0: the level's own gravity.
        pub gravity: f32,
        /// How far from its centre a planet pulls, in its radii.
        pub gravity_reach: f64,
        pub air: VoxelAir,
    }
}
