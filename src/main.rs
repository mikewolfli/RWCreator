//! Rust Widgets IDE main entry point
//! 
//! This is the main entry point for the Rust Widgets IDE application.

use rwide::IdeApp;
use rwcore::Platform;

fn main() {
    println!("Rust Widgets IDE starting...");
    
    // Create IDE application instance
    let mut app = IdeApp::new();
    
    // Initialize the IDE
    app.initialize();
    
    // Example usage: Create a new project
    app.create_new_project("TestProject", Platform::MacOs);
    
    // Example: Add a widget
    app.add_widget("Button", "btn_ok");
    
    // Example: Update widget properties
    app.update_widget_properties("btn_ok", serde_json::json!({
        "text": "OK",
        "width": 100,
        "height": 30
    }));
    
    // Example: Add event binding
    app.add_event_binding("btn_ok", "clicked", "on_btn_ok_clicked");
    
    // Example: Build project
    app.build_project(rwcore::BuildConfig::Debug);
    
    // Example: Run project
    app.run_project();
    
    println!("Rust Widgets IDE exiting...");
}
