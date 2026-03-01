//! Project management for Rust Widgets IDE
//! 
//! This module provides functionality for creating, loading, and managing projects.

use rwcore::{ProjectConfig, Platform, BuildConfig, Widget, EventBinding};
use rwcore::utils;

/// Project manager
pub struct Project {
    pub config: ProjectConfig,
    pub widgets: Option<Widget>,
    pub event_bindings: Vec<EventBinding>,
    pub resources: Vec<String>,
}

impl Project {
    /// Create a new project
    pub fn new(name: &str, platform: Platform) -> Self {
        let config = ProjectConfig {
            name: name.to_string(),
            version: "0.1.0".to_string(),
            authors: vec!["Your Name <your.email@example.com>".to_string()],
            platform,
            build_config: BuildConfig::Debug,
            dependencies: vec!["rust-widgets".to_string()],
        };
        
        Self {
            config,
            widgets: None,
            event_bindings: vec![],
            resources: vec![],
        }
    }
    
    /// Load a project from disk
    pub fn load(path: &str) -> Result<Self, String> {
        println!("Loading project from: {}", path);
        
        // Load project config
        let config_path = format!("{}/RustWidgets.toml", path);
        let config = if let Ok(v1_config) = utils::load_rust_widgets_config(&config_path) {
            v1_config.to_project_config()
        } else {
            utils::load_project_config(&config_path)?
        };
        
        // Load UI widgets
        let widgets_path = format!("{}/ui.widgets", path);
        let (widgets, event_bindings) = match utils::load_widgets_document(&widgets_path) {
            Ok(document) => (Some(document.root), document.event_bindings),
            Err(_) => match utils::load_ui_widgets(&widgets_path) {
                Ok(w) => (Some(w), vec![]),
                Err(_) => (None, vec![]),
            },
        };

        // Load resources (placeholder)
        let resources = vec![];

        Ok(Self {
            config,
            widgets,
            event_bindings,
            resources,
        })
    }
    
    /// Save the project to disk
    pub fn save(&self, path: &str) -> Result<(), String> {
        println!("Saving project to: {}", path);
        
        // Create directory if it doesn't exist
        std::fs::create_dir_all(path).map_err(|e| e.to_string())?;
        
        // Save project config
        let config_path = format!("{}/RustWidgets.toml", path);
        let v1_config = rwcore::RustWidgetsConfig::from_project_config(&self.config);
        utils::save_rust_widgets_config(&v1_config, &config_path)?;
        
        // Save UI widgets if present
        if let Some(widgets) = &self.widgets {
            let widgets_path = format!("{}/ui.widgets", path);
            let document = rwcore::WidgetsDocument::from_parts(
                widgets.clone(),
                self.event_bindings.clone(),
            );
            utils::save_widgets_document(&document, &widgets_path)?;
        }
        
        // Save resources (placeholder)
        
        Ok(())
    }
    
    /// Add a widget to the project
    pub fn add_widget(&mut self, widget: Widget) {
        if let Some(ref mut root_widget) = self.widgets {
            root_widget.children.push(widget);
        } else {
            self.widgets = Some(widget);
        }
    }
    
    /// Add an event binding to the project
    pub fn add_event_binding(&mut self, binding: EventBinding) {
        self.event_bindings.push(binding);
    }
    
    /// Add a resource to the project
    pub fn add_resource(&mut self, resource_path: &str) {
        self.resources.push(resource_path.to_string());
    }
    
    /// Update project configuration
    pub fn update_config(&mut self, config: ProjectConfig) {
        self.config = config;
    }
    
    /// Get project platform
    pub fn platform(&self) -> Platform {
        self.config.platform.clone()
    }
    
    /// Get project build configuration
    pub fn build_config(&self) -> BuildConfig {
        self.config.build_config.clone()
    }
    
    /// Set build configuration
    pub fn set_build_config(&mut self, config: BuildConfig) {
        self.config.build_config = config;
    }
}

/// Project template manager
pub struct ProjectTemplate {
    pub name: String,
    pub description: String,
    pub platform: Platform,
    pub files: Vec<(String, String)>, // (path, content)
}

impl ProjectTemplate {
    /// Create a new project template
    pub fn new(name: &str, description: &str, platform: Platform) -> Self {
        Self {
            name: name.to_string(),
            description: description.to_string(),
            platform,
            files: vec![],
        }
    }
    
    /// Add a file to the template
    pub fn add_file(&mut self, path: &str, content: &str) {
        self.files.push((path.to_string(), content.to_string()));
    }
    
    /// Generate project from template
    pub fn generate(&self, project_path: &str) -> Result<(), String> {
        println!("Generating project from template: {} at {}", self.name, project_path);
        
        // Create directory structure
        std::fs::create_dir_all(project_path).map_err(|e| e.to_string())?;
        
        // Write files
        for (path, content) in &self.files {
            let full_path = format!("{}/{}", project_path, path);
            if let Some(dir) = std::path::Path::new(&full_path).parent() {
                std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
            }
            std::fs::write(full_path, content).map_err(|e| e.to_string())?;
        }
        
        Ok(())
    }
}
