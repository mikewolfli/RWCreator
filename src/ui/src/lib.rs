//! UI components for Rust Widgets IDE
//! 
//! This module provides the UI components used in the IDE.

use rwcore::Widget;

/// IDE main window
pub struct MainWindow {
    pub title: String,
    pub width: u32,
    pub height: u32,
    pub widgets: Widget,
}

/// Welcome page component
pub struct WelcomePage {
    pub recent_projects: Vec<String>,
    pub templates: Vec<String>,
}

/// Project manager component
pub struct ProjectManager {
    pub project_files: Vec<String>,
    pub dependencies: Vec<String>,
}

/// Code editor component
pub struct CodeEditor {
    pub file_path: String,
    pub content: String,
    pub syntax_highlighting: bool,
}

/// UI designer component
pub struct UiDesigner {
    pub widgets: Widget,
    pub selected_widget: Option<String>,
}

/// Property inspector component
pub struct PropertyInspector {
    pub widget_id: Option<String>,
    pub properties: serde_json::Value,
}

/// Event binding editor component
pub struct EventBindingEditor {
    pub bindings: Vec<rwcore::EventBinding>,
}

/// Resource manager component
pub struct ResourceManager {
    pub resources: Vec<String>,
}

/// Build output component
pub struct BuildOutput {
    pub logs: Vec<String>,
    pub errors: Vec<String>,
}

/// Debugger component
pub struct Debugger {
    pub breakpoints: Vec<(String, u32)>,
    pub variables: Vec<(String, String)>,
}

/// Constructor implementations
impl MainWindow {
    pub fn new() -> Self {
        Self {
            title: "Rust Widgets IDE".to_string(),
            width: 1200,
            height: 800,
            widgets: Widget {
                id: "main_window".to_string(),
                widget_type: "Window".to_string(),
                properties: serde_json::json!({}),
                children: vec![],
            },
        }
    }
}

impl WelcomePage {
    pub fn new() -> Self {
        Self {
            recent_projects: vec![],
            templates: vec!["Empty Project".to_string(), "Hello World".to_string(), "Harmony Desktop".to_string()],
        }
    }
}

impl ProjectManager {
    pub fn new() -> Self {
        Self {
            project_files: vec![],
            dependencies: vec![],
        }
    }
}

impl CodeEditor {
    pub fn new(file_path: &str) -> Self {
        Self {
            file_path: file_path.to_string(),
            content: String::new(),
            syntax_highlighting: true,
        }
    }
}

impl UiDesigner {
    pub fn new() -> Self {
        Self {
            widgets: Widget {
                id: "root".to_string(),
                widget_type: "Container".to_string(),
                properties: serde_json::json!({}),
                children: vec![],
            },
            selected_widget: None,
        }
    }
}

impl PropertyInspector {
    pub fn new() -> Self {
        Self {
            widget_id: None,
            properties: serde_json::json!({}),
        }
    }
}

impl EventBindingEditor {
    pub fn new() -> Self {
        Self {
            bindings: vec![],
        }
    }
}

impl ResourceManager {
    pub fn new() -> Self {
        Self {
            resources: vec![],
        }
    }
}

impl BuildOutput {
    pub fn new() -> Self {
        Self {
            logs: vec![],
            errors: vec![],
        }
    }
}

impl Debugger {
    pub fn new() -> Self {
        Self {
            breakpoints: vec![],
            variables: vec![],
        }
    }
}
