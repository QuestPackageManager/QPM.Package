use schemars::JsonSchema;
use semver::Version;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::PathBuf};

use super::package::{DependencyId, EnvironmentMap, PackageConfig};

pub const QPM_SHARED_JSON: &str = "qpm2.shared.json";

// qpm.shared.json
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq, Eq)]
#[allow(non_snake_case)]
#[serde(rename_all = "camelCase")]
#[schemars(description = "Configuration for a shared package.")]
pub struct SharedPackageConfig {
    /// Package name
    #[schemars(description = "Package name")]
    pub config: PackageConfig,

    /// Restored dependencies
    #[schemars(description = "Restored dependencies")]
    pub restored_dependencies: BTreeMap<DependencyId, SharedDependencyInfo>,

    /// Restored environment variables
    #[schemars(description = "Restored environment variables")]
    pub env: EnvironmentMap,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq, Eq)]
#[allow(non_snake_case)]
#[serde(rename_all = "camelCase")]
#[schemars(description = "Dependency information for a shared package.")]
pub struct SharedDependencyInfo {
    /// Version of the dependency
    #[schemars(description = "Version of the dependency.")]
    pub restored_version: Version,

    /// The URL to download the dependency from. Useful for nightly/bleeding edge usage.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub qpkg_url: Option<String>,

    /// The sha256 checksum of the restored QPKG's content, if known. Lets a restore recognize
    /// an already-cached copy without re-downloading it, and detect when the content behind a
    /// dependency has changed since it was last resolved.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub qpkg_checksum: Option<String>,

    /// Binaries restored for this dependency
    #[serde(serialize_with = "super::paths::paths")]
    #[schemars(description = "Binaries for this dependency.")]
    pub restored_binaries: Vec<PathBuf>,

    /// Restored environment variables for the dependency
    #[schemars(description = "Restored environment variables for the dependency.")]
    pub restored_env: EnvironmentMap,
}
