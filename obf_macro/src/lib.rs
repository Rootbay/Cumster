use proc_macro::TokenStream;
use quote::quote;
use rand::Rng;
use syn::{LitStr, parse_macro_input};

struct ObfParams {
    len: usize,
    seed: u64,
    m1: u64,
    m2: u64,
    s1: u32,
    s2: u32,
    a1: u64,
    encrypted: Vec<u8>,
}

fn generate_obf_params(value: &str) -> ObfParams {
    let bytes = value.as_bytes();
    let len = bytes.len();

    let mut rng = rand::thread_rng();
    let seed: u64 = rng.r#gen();

    let m1: u64 = rng.r#gen::<u64>() | 1;
    let m2: u64 = rng.r#gen::<u64>() | 1;
    let s1: u32 = rng.gen_range(24..35);
    let s2: u32 = rng.gen_range(24..35);
    let a1: u64 = rng.r#gen::<u64>();

    let mut encrypted = Vec::new();
    let mut state = seed;
    for &b in bytes {
        state = state.wrapping_mul(m1).wrapping_add(a1);
        state ^= state >> s1;
        state = state.wrapping_mul(m2);
        state ^= state >> s2;
        encrypted.push(b ^ (state as u8));
    }

    ObfParams {
        len,
        seed,
        m1,
        m2,
        s1,
        s2,
        a1,
        encrypted,
    }
}

#[proc_macro]
pub fn obf(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as LitStr);
    let params = generate_obf_params(&input.value());
    
    let len = params.len;
    let seed = params.seed;
    let m1 = params.m1;
    let m2 = params.m2;
    let s1 = params.s1;
    let s2 = params.s2;
    let a1 = params.a1;
    let encrypted = params.encrypted;

    let expanded = quote! {
        {
            const L: usize = #len;
            static E: [u8; L] = [#(#encrypted),*];
            let mut d = [0u8; L];
            let mut s: u64 = #seed;
            let mut i = 0;
            while i < L {
                s = s.wrapping_mul(#m1).wrapping_add(#a1);
                s ^= s >> #s1;
                s = s.wrapping_mul(#m2);
                s ^= s >> #s2;
                d[i] = E[i] ^ (s as u8);
                i += 1;
            }
            unsafe { std::str::from_utf8_unchecked(&d).to_owned() }
        }
    };

    TokenStream::from(expanded)
}

#[proc_macro]
pub fn obf_bytes(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as LitStr);
    let params = generate_obf_params(&input.value());
    
    let len = params.len;
    let seed = params.seed;
    let m1 = params.m1;
    let m2 = params.m2;
    let s1 = params.s1;
    let s2 = params.s2;
    let a1 = params.a1;
    let encrypted = params.encrypted;

    let expanded = quote! {
        {
            const L: usize = #len;
            static E: [u8; L] = [#(#encrypted),*];
            let mut d = [0u8; L];
            let mut s: u64 = #seed;
            let mut i = 0;
            while i < L {
                s = s.wrapping_mul(#m1).wrapping_add(#a1);
                s ^= s >> #s1;
                s = s.wrapping_mul(#m2);
                s ^= s >> #s2;
                d[i] = E[i] ^ (s as u8);
                i += 1;
            }
            d
        }
    };

    TokenStream::from(expanded)
}
