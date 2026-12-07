#![forbid(unsafe_code)]
#![allow(non_snake_case)]

//! SigmaOS Impress integration component
//!
//! Provides LibreOffice Impress configuration and presentation management for SigmaOS.

use std::path::PathBuf;

fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"))
}

/// Impress configuration
#[derive(Debug, Clone)]
pub struct ImpressConfig {
    pub config_path: PathBuf,
    pub template_path: PathBuf,
}

impl Default for ImpressConfig {
    fn default() -> Self {
        Self {
            config_path: home_dir().join(".config/libreoffice/4/user"),
            template_path: PathBuf::from("/usr/share/libreoffice/share/template"),
        }
    }
}

impl ImpressConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_config_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.config_path = path.into();
        self
    }
}

/// Check if LibreOffice Impress is installed
pub fn is_impress_installed() -> bool {
    std::process::Command::new("libreoffice")
        .arg("--impress")
        .arg("--version")
        .output()
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_impress_config_default() {
        let config = ImpressConfig::new();
        assert_eq!(
            config.config_path,
            home_dir().join(".config/libreoffice/4/user")
        );
    }
}
