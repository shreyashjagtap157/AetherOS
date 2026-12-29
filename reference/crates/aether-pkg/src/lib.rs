//! `AetherOS` Package & Transactional Update Manager.
//!
//! Verifies package payload SHA-256 digests via `aether-crypto`, resolves
//! dependencies, and performs atomic install/remove state transitions.

#![allow(missing_docs)]

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackageManifest {
    pub name: String,
    pub version: String,
    pub sha256: [u8; 32],
    pub dependencies: Vec<String>,
}

#[derive(Default)]
pub struct PackageDb {
    installed: Vec<PackageManifest>,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum PkgError {
    DigestMismatch,
    MissingDependency,
    AlreadyInstalled,
    NotInstalled,
}

impl PackageDb {
    pub fn install(&mut self, manifest: PackageManifest, payload: &[u8]) -> Result<(), PkgError> {
        if self.installed.iter().any(|p| p.name == manifest.name) {
            return Err(PkgError::AlreadyInstalled);
        }
        let actual = aether_crypto::sha256(payload);
        if !aether_crypto::constant_time_eq(&actual, &manifest.sha256) {
            return Err(PkgError::DigestMismatch);
        }
        for dep in &manifest.dependencies {
            if !self.installed.iter().any(|p| p.name == *dep) {
                return Err(PkgError::MissingDependency);
            }
        }
        self.installed.push(manifest);
        Ok(())
    }

    pub fn remove(&mut self, name: &str) -> Result<(), PkgError> {
        let pos = self
            .installed
            .iter()
            .position(|p| p.name == name)
            .ok_or(PkgError::NotInstalled)?;
        self.installed.remove(pos);
        Ok(())
    }

    #[must_use]
    pub fn is_installed(&self, name: &str) -> bool {
        self.installed.iter().any(|p| p.name == name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn install_verifies_digest_and_dependencies() {
        let mut db = PackageDb::default();
        let payload = b"aether-shell-binary";
        let bad = PackageManifest {
            name: "aether-shell".into(),
            version: "1.0.0".into(),
            sha256: [0u8; 32],
            dependencies: vec![],
        };
        assert_eq!(db.install(bad, payload), Err(PkgError::DigestMismatch));

        let good = PackageManifest {
            name: "aether-shell".into(),
            version: "1.0.0".into(),
            sha256: aether_crypto::sha256(payload),
            dependencies: vec![],
        };
        assert_eq!(db.install(good, payload), Ok(()));
        assert!(db.is_installed("aether-shell"));
        assert_eq!(db.remove("aether-shell"), Ok(()));
    }
}
