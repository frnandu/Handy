use enigo::{Enigo, Keyboard, Settings};
use log::debug;

/// Types text directly into the active application using enigo.text()
/// This works across all applications without using the clipboard
pub fn paste(text: String, _app_handle: tauri::AppHandle) -> Result<(), String> {
    debug!("Attempting to type text: {}", text);
    
    // Try different approaches for Linux compatibility
    
    // Approach 1: Use enigo with explicit Linux settings
    #[cfg(target_os = "linux")]
    {
        // On Linux, try with a longer delay and use X11 backend explicitly
        std::thread::sleep(std::time::Duration::from_millis(100));
        
        let settings = Settings {
            linux_delay: 12, // microseconds between key events (default is 12)
            ..Default::default()
        };
        
        let mut enigo = Enigo::new(&settings)
            .map_err(|e| format!("Failed to initialize Enigo: {}", e))?;
        
        debug!("Typing text using enigo.text()");
        enigo
            .text(&text)
            .map_err(|e| format!("Failed to type text: {}", e))?;
        
        debug!("Text typed successfully");
    }
    
    // Approach for other platforms (macOS, Windows)
    #[cfg(not(target_os = "linux"))]
    {
        std::thread::sleep(std::time::Duration::from_millis(50));
        
        let mut enigo = Enigo::new(&Settings::default())
            .map_err(|e| format!("Failed to initialize Enigo: {}", e))?;
        
        enigo
            .text(&text)
            .map_err(|e| format!("Failed to type text: {}", e))?;
    }

    Ok(())
}
