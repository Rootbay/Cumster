use uiautomation::UIAutomation;
use uiautomation::patterns::UIValuePattern;

fn main() {
    let automation = UIAutomation::new().unwrap();
    let current = automation.get_focused_element().unwrap();
    
    println!("Focused element name: {:?}", current.get_name());
    println!("Control type: {:?}", current.get_control_type());
    println!("Is password: {:?}", current.is_password());

    if let Ok(value_pattern) = current.get_pattern::<UIValuePattern>() {
        println!("Value pattern available.");
        println!("Value: {:?}", value_pattern.get_value());
    } else {
        println!("Value pattern not available.");
    }
}


