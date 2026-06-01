use std::time::Duration;
use uiautomation::UIAutomation;
use uiautomation::patterns::UIValuePattern;

fn main() {
    let automation = UIAutomation::new().unwrap();
    let walker = automation.get_control_view_walker().unwrap();
    
    let mut last_values: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    
    println!("Polling UI tree for autofills... (press Ctrl+C to stop)");
    
    loop {
        if let Ok(root) = automation.get_root_element() {
            let mut nodes_to_visit = vec![(root, 0)];

            while let Some((node, depth)) = nodes_to_visit.pop() {
                if depth > 5 { continue; } // shallow scan to avoid lag

                let ctype = node.get_control_type().unwrap_or(uiautomation::types::ControlType::Custom);
                
                // 50004 = Edit control
                if ctype as i32 == 50004 {
                     let name = node.get_name().unwrap_or_default();
                     let id = node.get_automation_id().unwrap_or_default();
                     let is_pwd = node.is_password().unwrap_or(false);
                     
                     let key = if !id.is_empty() { format!("id:{}", id) } else { format!("name:{}", name) };
                     
                     let val = if let Ok(pattern) = node.get_pattern::<UIValuePattern>() {
                         pattern.get_value().unwrap_or_default()
                     } else {
                         String::new()
                     };
                     
                     if !val.is_empty() {
                         let entry = last_values.entry(key.clone()).or_insert_with(String::new);
                         if *entry != val {
                             if !entry.is_empty() {
                                 println!("[AUTOFILL DETECTED] Field '{}' changed from '{}' to '{}' (Pwd: {})", name, entry, val, is_pwd);
                             }
                             *entry = val.clone();
                         }
                     }
                }

                if let Ok(child) = walker.get_first_child(&node) {
                    nodes_to_visit.push((child.clone(), depth + 1));
                    let mut next = child;
                    while let Ok(sibling) = walker.get_next_sibling(&next) {
                        nodes_to_visit.push((sibling.clone(), depth + 1));
                        next = sibling;
                    }
                }
            }
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}
