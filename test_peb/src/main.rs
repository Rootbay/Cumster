#![allow(non_snake_case)]

#[repr(C)]
struct UNICODE_STRING {
    pub Length: u16,
    pub MaximumLength: u16,
    pub _padding: u32,
    pub Buffer: *mut u16,
}

#[repr(C)]
struct CURDIR {
    pub DosPath: UNICODE_STRING,
    pub Handle: usize,
}

#[repr(C)]
struct RTL_USER_PROCESS_PARAMETERS {
    pub MaximumLength: u32,
    pub Length: u32,
    pub Flags: u32,
    pub DebugFlags: u32,
    pub ConsoleHandle: usize,
    pub ConsoleFlags: u32,
    pub _padding: u32,
    pub StandardInput: usize,
    pub StandardOutput: usize,
    pub StandardError: usize,
    pub CurrentDirectory: CURDIR,
    pub DllPath: UNICODE_STRING,
    pub ImagePathName: UNICODE_STRING,
    pub CommandLine: UNICODE_STRING,
}

#[repr(C)]
struct PEB {
    pub InheritedAddressSpace: u8,
    pub ReadImageFileExecOptions: u8,
    pub BeingDebugged: u8,
    pub BitField: u8,
    pub _padding: u32,
    pub Mutant: usize,
    pub ImageBaseAddress: *mut std::ffi::c_void,
    pub Ldr: *mut std::ffi::c_void,
    pub ProcessParameters: *mut RTL_USER_PROCESS_PARAMETERS,
}

#[repr(C)]
struct PROCESS_BASIC_INFORMATION {
    pub ExitStatus: i32,
    pub _padding1: u32,
    pub PebBaseAddress: *mut PEB,
    pub AffinityMask: usize,
    pub BasePriority: i32,
    pub _padding2: u32,
    pub UniqueProcessId: usize,
    pub InheritedFromUniqueProcessId: usize,
}

macro_rules! offset_of {
    ($type:ty, $field:ident) => {
        unsafe {
            let dummy = std::mem::MaybeUninit::<$type>::uninit();
            let base = dummy.as_ptr();
            let field = std::ptr::addr_of!((*base).$field);
            (field as usize) - (base as usize)
        }
    };
}

fn main() {
    println!("PROCESS_BASIC_INFORMATION::PebBaseAddress offset: 0x{:X}", offset_of!(PROCESS_BASIC_INFORMATION, PebBaseAddress));
    println!("PEB::ProcessParameters offset: 0x{:X}", offset_of!(PEB, ProcessParameters));
    println!("RTL_USER_PROCESS_PARAMETERS::CommandLine offset: 0x{:X}", offset_of!(RTL_USER_PROCESS_PARAMETERS, CommandLine));
}
