use uiautomation::UIAutomation;
use uiautomation::patterns::UIValuePattern;

fn main() {
    let automation = UIAutomation::new().unwrap();
    let root = automation.get_root_element().unwrap();
    let walker = automation.get_control_view_walker().unwrap();

    let mut nodes_to_visit = vec![(root, 0)];

    while let Some((node, depth)) = nodes_to_visit.pop() {
        if depth > 10 { continue; } // limit depth to avoid freezing

        let name = node.get_name().unwrap_or_default();
        let class = node.get_classname().unwrap_or_default();
        let ctype = node.get_control_type().unwrap_or(uiautomation::types::ControlType::Custom);
        
        // 50004 = Edit control
        if ctype as i32 == 50004 {
             let id = node.get_automation_id().unwrap_or_default();
             
             let val = if let Ok(pattern) = node.get_pattern::<UIValuePattern>() {
                 pattern.get_value().unwrap_or_default()
             } else {
                 String::new()
             };
             
             if !val.is_empty() {
                 println!("Found Edit Node: class={}, name='{}', id='{}', value='{}'", class, name, id, val);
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
