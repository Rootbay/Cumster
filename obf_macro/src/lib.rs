use proc_macro::TokenStream;
use quote::quote;
use rand::Rng;
use syn::{LitByteStr, LitStr, parse_macro_input};

struct ObfParams {
    len: usize,
    seed: u64,
    inc: u64,
    shift1: u32,
    shift2: u32,
    shift3: u32,
    encrypted: Vec<u8>,
}

fn generate_obf_params(value: &[u8]) -> ObfParams {
    let len = value.len();
    
    // Deterministic compile-time seeding if environment variable is set
    let mut rng = if let Ok(val) = std::env::var("OBF_MACRO_SEED") {
        use rand::SeedableRng;
        let mut hasher = 5381u64;
        for byte in val.bytes() {
            hasher = hasher.wrapping_mul(33).wrapping_add(byte as u64);
        }
        for &byte in value {
            hasher = hasher.wrapping_mul(33).wrapping_add(byte as u64);
        }
        rand::rngs::StdRng::seed_from_u64(hasher)
    } else {
        use rand::SeedableRng;
        let seed: [u8; 32] = rand::thread_rng().gen();
        rand::rngs::StdRng::from_seed(seed)
    };
    
    let seed: u64 = rng.gen();
    let inc: u64 = rng.gen::<u64>() | 1; // Weyl sequence increment must be odd for full period
    
    // Mathematically sound shifts for 64-bit integer avalanching/mixing
    let shift1: u32 = rng.gen_range(27..=33);
    let shift2: u32 = rng.gen_range(27..=33);
    let shift3: u32 = rng.gen_range(27..=33);
    
    let mut encrypted = Vec::with_capacity(len);
    let mut s = seed;
    for &b in value {
        s = s.wrapping_add(inc);
        let mut z = s;
        z ^= z >> shift1;
        z = z.wrapping_mul(0xBF58476D1CE4E5B9);
        z ^= z >> shift2;
        z = z.wrapping_mul(0x94D049BB133111EB);
        z ^= z >> shift3;
        encrypted.push(b ^ (z as u8));
    }
    
    ObfParams {
        len,
        seed,
        inc,
        shift1,
        shift2,
        shift3,
        encrypted,
    }
}

enum LitStrOrByteStr {
    Str(LitStr),
    ByteStr(LitByteStr),
}

impl syn::parse::Parse for LitStrOrByteStr {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let fork = input.fork();
        if let Ok(lit) = fork.parse::<LitByteStr>() {
            let _ = input.parse::<LitByteStr>();
            Ok(LitStrOrByteStr::ByteStr(lit))
        } else {
            let lit = input.parse::<LitStr>()?;
            Ok(LitStrOrByteStr::Str(lit))
        }
    }
}

impl LitStrOrByteStr {
    fn bytes(&self) -> Vec<u8> {
        match self {
            LitStrOrByteStr::Str(lit) => lit.value().into_bytes(),
            LitStrOrByteStr::ByteStr(lit) => lit.value(),
        }
    }
}

#[proc_macro]
pub fn obf(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as LitStr);
    let value_bytes = input.value().into_bytes();
    let params = generate_obf_params(&value_bytes);
    
    let len = params.len;
    let seed = params.seed;
    let inc = params.inc;
    let shift1 = params.shift1;
    let shift2 = params.shift2;
    let shift3 = params.shift3;
    let encrypted = params.encrypted;
    
    // Check stack buffer threshold limit configuration
    let stack_limit = if let Ok(val) = std::env::var("OBF_STACK_LIMIT") {
        val.parse::<usize>().unwrap_or(1024)
    } else {
        1024
    };
    
    let is_std = cfg!(feature = "std");
    let is_alloc = cfg!(feature = "alloc") || is_std;
    
    if len > stack_limit && !is_alloc {
        return syn::Error::new(
            input.span(),
            format!("String length ({}) exceeds stack allocation limit ({}) and 'alloc' feature is disabled!", len, stack_limit)
        ).to_compile_error().into();
    }
    
    let decrypt_step = quote! {
        s = s.wrapping_add(#inc);
        let mut z = s;
        z ^= z >> #shift1;
        z = z.wrapping_mul(0xBF58476D1CE4E5B9);
        z ^= z >> #shift2;
        z = z.wrapping_mul(0x94D049BB133111EB);
        z ^= z >> #shift3;
    };

    let (data_field, new_impl, drop_impl) = if len <= stack_limit {
        (
            quote! { data: [u8; L] },
            quote! {
                let mut data = [0u8; L];
                let mut s: u64 = ::core::hint::black_box(#seed);
                let mut i = 0;
                while i < L {
                    #decrypt_step
                    data[i] = E[i] ^ (z as u8);
                    i += 1;
                }
                Self { data }
            },
            quote! {
                unsafe {
                    let ptr = self.data.as_mut_ptr();
                    let mut i = 0;
                    while i < L {
                        ::core::ptr::write_volatile(ptr.add(i), 0);
                        i += 1;
                    }
                }
            }
        )
    } else {
        let vec_type = if is_std {
            quote! { ::std::vec::Vec }
        } else {
            quote! { ::alloc::vec::Vec }
        };
        
        (
            quote! { data: #vec_type<u8> },
            quote! {
                let mut data = #vec_type::new();
                data.resize(L, 0u8);
                let mut s: u64 = ::core::hint::black_box(#seed);
                let mut i = 0;
                while i < L {
                    #decrypt_step
                    data[i] = E[i] ^ (z as u8);
                    i += 1;
                }
                Self { data }
            },
            quote! {
                unsafe {
                    let ptr = self.data.as_mut_ptr();
                    let cap = self.data.capacity();
                    let mut i = 0;
                    while i < cap {
                        ::core::ptr::write_volatile(ptr.add(i), 0);
                        i += 1;
                    }
                }
            }
        )
    };

    let mut extra_impls = Vec::new();
    
    if is_alloc {
        let string_type = if is_std {
            quote! { ::std::string::String }
        } else {
            quote! { ::alloc::string::String }
        };
        
        let to_owned_call = if is_std {
            quote! { val.as_str().to_owned() }
        } else {
            quote! { ::alloc::borrow::ToOwned::to_owned(val.as_str()) }
        };
        
        extra_impls.push(quote! {
            impl ::core::convert::From<DecryptedTemp> for #string_type {
                #[inline(always)]
                fn from(val: DecryptedTemp) -> Self {
                    #to_owned_call
                }
            }
        });
    }
    
    if is_std {
        extra_impls.push(quote! {
            impl ::core::convert::AsRef<::std::path::Path> for DecryptedTemp {
                #[inline(always)]
                fn as_ref(&self) -> &::std::path::Path {
                    ::std::path::Path::new(self.as_str())
                }
            }
            
            impl ::core::convert::AsRef<::std::ffi::OsStr> for DecryptedTemp {
                #[inline(always)]
                fn as_ref(&self) -> &::std::ffi::OsStr {
                    ::std::ffi::OsStr::new(self.as_str())
                }
            }
            
            impl ::std::error::Error for DecryptedTemp {}
        });
    }

    let expanded = quote! {
        {
            const L: usize = #len;
            static E: [u8; L] = [#(#encrypted),*];
            
            struct DecryptedTemp {
                #data_field
            }
            
            impl DecryptedTemp {
                #[inline(always)]
                fn new() -> Self {
                    #new_impl
                }
                #[inline(always)]
                fn as_str(&self) -> &str {
                    unsafe { ::core::str::from_utf8_unchecked(&self.data) }
                }
            }
            
            impl ::core::ops::Deref for DecryptedTemp {
                type Target = str;
                #[inline(always)]
                fn deref(&self) -> &Self::Target {
                    self.as_str()
                }
            }
            
            impl ::core::ops::Drop for DecryptedTemp {
                #[inline(always)]
                fn drop(&mut self) {
                    #drop_impl
                }
            }
            
            impl ::core::fmt::Display for DecryptedTemp {
                #[inline(always)]
                fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                    ::core::fmt::Display::fmt(self.as_str(), f)
                }
            }
            
            impl ::core::fmt::Debug for DecryptedTemp {
                #[inline(always)]
                fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                    ::core::fmt::Debug::fmt(self.as_str(), f)
                }
            }
            
            impl ::core::cmp::PartialEq<&str> for DecryptedTemp {
                #[inline(always)]
                fn eq(&self, other: &&str) -> bool {
                    self.as_str() == *other
                }
            }
            
            impl ::core::convert::AsRef<[u8]> for DecryptedTemp {
                #[inline(always)]
                fn as_ref(&self) -> &[u8] {
                    self.as_str().as_bytes()
                }
            }
            
            #(#extra_impls)*
            
            DecryptedTemp::new()
        }
    };

    TokenStream::from(expanded)
}

#[proc_macro]
pub fn obf_bytes(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as LitStrOrByteStr);
    let value_bytes = input.bytes();
    let params = generate_obf_params(&value_bytes);
    
    let len = params.len;
    let seed = params.seed;
    let inc = params.inc;
    let shift1 = params.shift1;
    let shift2 = params.shift2;
    let shift3 = params.shift3;
    let encrypted = params.encrypted;
    
    // Check stack buffer threshold limit configuration
    let stack_limit = if let Ok(val) = std::env::var("OBF_STACK_LIMIT") {
        val.parse::<usize>().unwrap_or(1024)
    } else {
        1024
    };
    
    let is_std = cfg!(feature = "std");
    let is_alloc = cfg!(feature = "alloc") || is_std;
    
    let span = match &input {
        LitStrOrByteStr::Str(lit) => lit.span(),
        LitStrOrByteStr::ByteStr(lit) => lit.span(),
    };
    
    if len > stack_limit && !is_alloc {
        return syn::Error::new(
            span,
            format!("Byte string length ({}) exceeds stack allocation limit ({}) and 'alloc' feature is disabled!", len, stack_limit)
        ).to_compile_error().into();
    }
    
    let decrypt_step = quote! {
        s = s.wrapping_add(#inc);
        let mut z = s;
        z ^= z >> #shift1;
        z = z.wrapping_mul(0xBF58476D1CE4E5B9);
        z ^= z >> #shift2;
        z = z.wrapping_mul(0x94D049BB133111EB);
        z ^= z >> #shift3;
    };

    let (data_field, new_impl, drop_impl) = if len <= stack_limit {
        (
            quote! { data: [u8; L] },
            quote! {
                let mut data = [0u8; L];
                let mut s: u64 = ::core::hint::black_box(#seed);
                let mut i = 0;
                while i < L {
                    #decrypt_step
                    data[i] = E[i] ^ (z as u8);
                    i += 1;
                }
                Self { data }
            },
            quote! {
                unsafe {
                    let ptr = self.data.as_mut_ptr();
                    let mut i = 0;
                    while i < L {
                        ::core::ptr::write_volatile(ptr.add(i), 0);
                        i += 1;
                    }
                }
            }
        )
    } else {
        let vec_type = if is_std {
            quote! { ::std::vec::Vec }
        } else {
            quote! { ::alloc::vec::Vec }
        };
        
        (
            quote! { data: #vec_type<u8> },
            quote! {
                let mut data = #vec_type::new();
                data.resize(L, 0u8);
                let mut s: u64 = ::core::hint::black_box(#seed);
                let mut i = 0;
                while i < L {
                    #decrypt_step
                    data[i] = E[i] ^ (z as u8);
                    i += 1;
                }
                Self { data }
            },
            quote! {
                unsafe {
                    let ptr = self.data.as_mut_ptr();
                    let cap = self.data.capacity();
                    let mut i = 0;
                    while i < cap {
                        ::core::ptr::write_volatile(ptr.add(i), 0);
                        i += 1;
                    }
                }
            }
        )
    };

    let expanded = quote! {
        {
            const L: usize = #len;
            static E: [u8; L] = [#(#encrypted),*];
            
            struct DecryptedBytesTemp {
                #data_field
            }
            
            impl DecryptedBytesTemp {
                #[inline(always)]
                fn new() -> Self {
                    #new_impl
                }
            }
            
            impl ::core::ops::Deref for DecryptedBytesTemp {
                type Target = [u8];
                #[inline(always)]
                fn deref(&self) -> &Self::Target {
                    &self.data
                }
            }
            
            impl ::core::ops::Drop for DecryptedBytesTemp {
                #[inline(always)]
                fn drop(&mut self) {
                    #drop_impl
                }
            }
            
            impl ::core::cmp::PartialEq<[u8; L]> for DecryptedBytesTemp {
                #[inline(always)]
                fn eq(&self, other: &[u8; L]) -> bool {
                    &self.data[..] == &other[..]
                }
            }
            
            impl ::core::cmp::PartialEq<&[u8]> for DecryptedBytesTemp {
                #[inline(always)]
                fn eq(&self, other: &&[u8]) -> bool {
                    &self.data[..] == *other
                }
            }
            
            impl ::core::convert::AsRef<[u8]> for DecryptedBytesTemp {
                #[inline(always)]
                fn as_ref(&self) -> &[u8] {
                    &self.data
                }
            }
            
            DecryptedBytesTemp::new()
        }
    };

    TokenStream::from(expanded)
}

#[proc_macro]
pub fn obf_include_bytes(input: TokenStream) -> TokenStream {
    let input_lit = parse_macro_input!(input as LitStr);
    let relative_path = input_lit.value();
    
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default();
    let path = std::path::Path::new(&manifest_dir).join(relative_path);
    
    let value_bytes = std::fs::read(&path).expect(&format!("obf_include_bytes! could not read file: {:?}", path));
    let params = generate_obf_params(&value_bytes);
    
    let len = params.len;
    let seed = params.seed;
    let inc = params.inc;
    let shift1 = params.shift1;
    let shift2 = params.shift2;
    let shift3 = params.shift3;
    let encrypted = params.encrypted;
    
    let stack_limit = if let Ok(val) = std::env::var("OBF_STACK_LIMIT") {
        val.parse::<usize>().unwrap_or(1024)
    } else {
        1024
    };
    
    let is_std = cfg!(feature = "std");
    let is_alloc = cfg!(feature = "alloc") || is_std;
    
    if len > stack_limit && !is_alloc {
        return syn::Error::new(
            input_lit.span(),
            format!("Byte string length ({}) exceeds stack allocation limit ({}) and 'alloc' feature is disabled!", len, stack_limit)
        ).to_compile_error().into();
    }
    
    let decrypt_step = quote! {
        s = s.wrapping_add(#inc);
        let mut z = s;
        z ^= z >> #shift1;
        z = z.wrapping_mul(0xBF58476D1CE4E5B9);
        z ^= z >> #shift2;
        z = z.wrapping_mul(0x94D049BB133111EB);
        z ^= z >> #shift3;
    };

    let (data_field, new_impl, drop_impl) = if len <= stack_limit {
        (
            quote! { data: [u8; L] },
            quote! {
                let mut data = [0u8; L];
                let mut s: u64 = ::core::hint::black_box(#seed);
                let mut i = 0;
                while i < L {
                    #decrypt_step
                    data[i] = E[i] ^ (z as u8);
                    i += 1;
                }
                Self { data }
            },
            quote! {
                unsafe {
                    let ptr = self.data.as_mut_ptr();
                    let mut i = 0;
                    while i < L {
                        ::core::ptr::write_volatile(ptr.add(i), 0);
                        i += 1;
                    }
                }
            }
        )
    } else {
        let vec_type = if is_std {
            quote! { ::std::vec::Vec }
        } else {
            quote! { ::alloc::vec::Vec }
        };
        
        (
            quote! { data: #vec_type<u8> },
            quote! {
                let mut data = #vec_type::new();
                data.resize(L, 0u8);
                let mut s: u64 = ::core::hint::black_box(#seed);
                let mut i = 0;
                while i < L {
                    #decrypt_step
                    data[i] = E[i] ^ (z as u8);
                    i += 1;
                }
                Self { data }
            },
            quote! {
                unsafe {
                    let ptr = self.data.as_mut_ptr();
                    let cap = self.data.capacity();
                    let mut i = 0;
                    while i < cap {
                        ::core::ptr::write_volatile(ptr.add(i), 0);
                        i += 1;
                    }
                }
            }
        )
    };

    let expanded = quote! {
        {
            const L: usize = #len;
            static E: [u8; L] = [#(#encrypted),*];
            
            struct DecryptedBytesTemp {
                #data_field
            }
            
            impl DecryptedBytesTemp {
                #[inline(always)]
                fn new() -> Self {
                    #new_impl
                }
            }
            
            impl ::core::ops::Deref for DecryptedBytesTemp {
                type Target = [u8];
                #[inline(always)]
                fn deref(&self) -> &Self::Target {
                    &self.data
                }
            }
            
            impl ::core::ops::Drop for DecryptedBytesTemp {
                #[inline(always)]
                fn drop(&mut self) {
                    #drop_impl
                }
            }
            
            impl ::core::cmp::PartialEq<[u8; L]> for DecryptedBytesTemp {
                #[inline(always)]
                fn eq(&self, other: &[u8; L]) -> bool {
                    &self.data[..] == &other[..]
                }
            }
            
            impl ::core::cmp::PartialEq<&[u8]> for DecryptedBytesTemp {
                #[inline(always)]
                fn eq(&self, other: &&[u8]) -> bool {
                    &self.data[..] == *other
                }
            }
            
            impl ::core::convert::AsRef<[u8]> for DecryptedBytesTemp {
                #[inline(always)]
                fn as_ref(&self) -> &[u8] {
                    &self.data
                }
            }
            
            DecryptedBytesTemp::new()
        }
    };

    TokenStream::from(expanded)
}
