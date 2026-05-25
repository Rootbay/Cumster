fn main() {
    println!("CONTEXT size: {}", std::mem::size_of::<windows::Win32::System::Diagnostics::Debug::CONTEXT>());
    println!("CONTEXT align: {}", std::mem::align_of::<windows::Win32::System::Diagnostics::Debug::CONTEXT>());
}
