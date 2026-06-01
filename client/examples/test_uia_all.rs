use uiautomation::UIAutomation;
use uiautomation::patterns::UIValuePattern;

fn main() {
    let automation = UIAutomation::new().unwrap();
    let root = automation.get_root_element().unwrap();
    let walker = automation.get_control_view_walker().unwrap();

    let mut nodes_to_visit = vec![(root, 0)];

    while let Some((node, depth)) = nodes_to_visit.pop() {
        if depth > 4 { continue; } // limit depth to avoid freezing

        let name = node.get_name().unwrap_or_default();
        let class = node.get_classname().unwrap_or_default();
        
        if class.to_lowercase().contains("chrome") || class.to_lowercase().contains("edge") || class.to_lowercase().contains("firefox") {
             println!("Found Browser Window: {}", name);
             if let Ok(current_focus) = automation.get_focused_element() {
                 println!("  Currently focused inside: {:?}", current_focus.get_name());
                 if let Ok(val) = current_focus.get_pattern::<UIValuePattern>() {
                      println!("  Value: {:?}", val.get_value());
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
