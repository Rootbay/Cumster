use std::time::Instant;
use uiautomation::UIAutomation;
use uiautomation::patterns::UIValuePattern;

fn main() {
    let automation = UIAutomation::new().unwrap();
    let walker = automation.get_control_view_walker().unwrap();
    let current = automation.get_focused_element().unwrap();
    
    // Find top-level window or form
    let mut root_node = current.clone();
    for _ in 0..10 {
        if let Ok(parent) = walker.get_parent(&root_node) {
            root_node = parent;
        } else {
            break;
        }
    }
    
    println!("Scanning from: {:?}", root_node.get_name());
    let start = Instant::now();
    
    fn scan_element(walker: &uiautomation::UITreeWalker, element: &uiautomation::UIElement, depth: i32) {
        if depth > 50 { return; }
        
        if let Ok(control_type) = element.get_control_type() {
            if control_type as i32 == 50004 { // Edit control
                let name = element.get_name().unwrap_or_default();
                let is_pwd = element.is_password().unwrap_or(false);
                let value = if let Ok(pattern) = element.get_pattern::<UIValuePattern>() {
                    pattern.get_value().unwrap_or_default()
                } else {
                    String::new()
                };
                
                if !value.is_empty() {
                    println!("Found Field: name='{}', is_pwd={}, value='{}'", name, is_pwd, value);
                }
            }
        }
        
        if let Ok(child) = walker.get_first_child(element) {
            scan_element(walker, &child, depth + 1);
            let mut next = child;
            while let Ok(sibling) = walker.get_next_sibling(&next) {
                scan_element(walker, &sibling, depth + 1);
                next = sibling;
            }
        }
    }
    
    scan_element(&walker, &root_node, 0);
    println!("Scan took: {:?}", start.elapsed());
}
