//! Core functionality for Rust Widgets IDE
//! 
//! This module provides the fundamental types and utilities used across the IDE.

/// Represents a platform target
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Platform {
    Windows,
    MacOs,
    Linux,
    Harmony,
}

/// Represents a build configuration
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum BuildConfig {
    Debug,
    Release,
}

/// Project configuration structure
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ProjectConfig {
    pub name: String,
    pub version: String,
    pub authors: Vec<String>,
    pub platform: Platform,
    pub build_config: BuildConfig,
    pub dependencies: Vec<String>,
}

/// UI widget structure
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Widget {
    pub id: String,
    pub widget_type: String,
    pub properties: serde_json::Value,
    pub children: Vec<Widget>,
}

/// Event binding structure
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EventBinding {
    pub widget_id: String,
    pub event: String,
    pub handler: String,
}

/// RustWidgets.toml schema version for project configuration.
pub const RUST_WIDGETS_TOML_SCHEMA_VERSION: u32 = 1;

/// .widgets schema version for UI document.
pub const WIDGETS_SCHEMA_VERSION: u32 = 1;

/// Build options stored in RustWidgets.toml.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BuildOptions {
    pub default_config: BuildConfig,
}

/// Resource options stored in RustWidgets.toml.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ResourceOptions {
    pub search_paths: Vec<String>,
}

/// Harmony desktop options stored in RustWidgets.toml.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct HarmonyOptions {
    pub app_id: String,
    pub profile: String,
}

/// Standardized RustWidgets.toml document schema.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RustWidgetsConfig {
    pub schema_version: u32,
    pub name: String,
    pub version: String,
    pub authors: Vec<String>,
    pub targets: Vec<Platform>,
    pub build: BuildOptions,
    pub dependencies: Vec<String>,
    pub resources: ResourceOptions,
    pub harmony: Option<HarmonyOptions>,
}

/// Optional metadata section for .widgets files.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WidgetsMetadata {
    pub canvas_width: Option<u32>,
    pub canvas_height: Option<u32>,
}

/// Standardized .widgets document schema.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct WidgetsDocument {
    pub schema_version: u32,
    pub root: Widget,
    pub event_bindings: Vec<EventBinding>,
    pub metadata: Option<WidgetsMetadata>,
}

impl RustWidgetsConfig {
    /// Build v1 RustWidgets.toml config from legacy ProjectConfig.
    pub fn from_project_config(project: &ProjectConfig) -> Self {
        Self {
            schema_version: RUST_WIDGETS_TOML_SCHEMA_VERSION,
            name: project.name.clone(),
            version: project.version.clone(),
            authors: project.authors.clone(),
            targets: vec![project.platform.clone()],
            build: BuildOptions {
                default_config: project.build_config.clone(),
            },
            dependencies: project.dependencies.clone(),
            resources: ResourceOptions::default(),
            harmony: None,
        }
    }

    /// Convert v1 RustWidgets.toml config to legacy ProjectConfig.
    pub fn to_project_config(&self) -> ProjectConfig {
        let platform = self
            .targets
            .first()
            .cloned()
            .unwrap_or(Platform::Linux);

        ProjectConfig {
            name: self.name.clone(),
            version: self.version.clone(),
            authors: self.authors.clone(),
            platform,
            build_config: self.build.default_config.clone(),
            dependencies: self.dependencies.clone(),
        }
    }
}

impl WidgetsDocument {
    /// Build v1 .widgets document from root widget + event bindings.
    pub fn from_parts(root: Widget, event_bindings: Vec<EventBinding>) -> Self {
        Self {
            schema_version: WIDGETS_SCHEMA_VERSION,
            root,
            event_bindings,
            metadata: None,
        }
    }
}

/// Utility functions for working with projects
pub mod utils {
    use super::*;
    
    /// Load project configuration from file
    pub fn load_project_config(path: &str) -> Result<ProjectConfig, String> {
        let content = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let config: ProjectConfig = toml::from_str(&content).map_err(|e| e.to_string())?;
        Ok(config)
    }
    
    /// Save project configuration to file
    pub fn save_project_config(config: &ProjectConfig, path: &str) -> Result<(), String> {
        let content = toml::to_string_pretty(config).map_err(|e| e.to_string())?;
        std::fs::write(path, content).map_err(|e| e.to_string())?;
        Ok(())
    }

    /// Load standardized RustWidgets.toml document.
    pub fn load_rust_widgets_config(path: &str) -> Result<RustWidgetsConfig, String> {
        let content = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let config: RustWidgetsConfig = toml::from_str(&content).map_err(|e| e.to_string())?;
        Ok(config)
    }

    /// Save standardized RustWidgets.toml document.
    pub fn save_rust_widgets_config(config: &RustWidgetsConfig, path: &str) -> Result<(), String> {
        let content = toml::to_string_pretty(config).map_err(|e| e.to_string())?;
        std::fs::write(path, content).map_err(|e| e.to_string())?;
        Ok(())
    }

    /// Load standardized .widgets document.
    pub fn load_widgets_document(path: &str) -> Result<WidgetsDocument, String> {
        let content = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let document: WidgetsDocument = serde_json::from_str(&content).map_err(|e| e.to_string())?;
        Ok(document)
    }

    /// Save standardized .widgets document.
    pub fn save_widgets_document(document: &WidgetsDocument, path: &str) -> Result<(), String> {
        let content = serde_json::to_string_pretty(document).map_err(|e| e.to_string())?;
        std::fs::write(path, content).map_err(|e| e.to_string())?;
        Ok(())
    }
    
    /// Load UI widget structure from file
    pub fn load_ui_widgets(path: &str) -> Result<Widget, String> {
        let content = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        if let Ok(document) = serde_json::from_str::<WidgetsDocument>(&content) {
            return Ok(document.root);
        }

        let widgets: Widget = serde_json::from_str(&content).map_err(|e| e.to_string())?;
        Ok(widgets)
    }
    
    /// Save UI widget structure to file
    pub fn save_ui_widgets(widgets: &Widget, path: &str) -> Result<(), String> {
        let document = WidgetsDocument::from_parts(widgets.clone(), vec![]);
        let content = serde_json::to_string_pretty(&document).map_err(|e| e.to_string())?;
        std::fs::write(path, content).map_err(|e| e.to_string())?;
        Ok(())
    }
}
