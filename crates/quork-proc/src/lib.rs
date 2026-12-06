//! Quork procedural macros crate

#![warn(clippy::pedantic)]
#![warn(missing_docs)]

use manyhow::manyhow;
use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use syn::{parse_macro_input, DeriveInput, LitStr};

mod const_str;
mod enum_list;
mod from_tuple;
mod new;
mod sized_string;
mod strip_enum;
mod time_fn;
mod trim_lines;

#[macro_use]
extern crate quote;

/// Create an additional enum with all values stripped
#[manyhow(proc_macro_derive(Strip, attributes(stripped_meta, stripped)))]
pub fn strip_enum(input: DeriveInput) -> manyhow::Result<TokenStream2> {
    strip_enum::strip_enum(&input)
}

/// Implement [`quork::ListVariants`] for enums
#[manyhow(proc_macro_derive(ListVariants))]
pub fn derive_enum_list(ast: DeriveInput) -> manyhow::Result<TokenStream2> {
    enum_list::enum_list(&ast)
}

/// Implement `const_to_string` for enum variants.
///
/// Converts an enum variant to a string literal, within a constant context.
#[proc_macro_derive(ConstStr)]
pub fn derive_const_str(input: TokenStream) -> TokenStream {
    let ast = parse_macro_input!(input as DeriveInput);
    const_str::derive(&ast).into()
}

/// Implement `new` fn for structs
///
/// Will follow the form of `new(field: Type, ...) -> Self`, where all fields are required.
#[manyhow(proc_macro_derive(New))]
pub fn derive_new(input: DeriveInput) -> manyhow::Result<TokenStream2> {
    new::derive(&input)
}

/// Implement the [`std::convert::From`] trait for converting tuples into tuple structs
#[manyhow(proc_macro_derive(FromTuple))]
pub fn derive_from_tuple(input: DeriveInput) -> manyhow::Result<TokenStream2> {
    from_tuple::derive(&input)
}

/// Time a given function
///
/// Measures the start and finish times of the function, and prints them at the end of the function.
///
/// You can pass "s", "ms", "ns"
#[proc_macro_attribute]
pub fn time(args: TokenStream, input: TokenStream) -> TokenStream {
    let args_str = args.to_string();
    let fmt = match args_str.as_str() {
        "ms" | "milliseconds" => time_fn::TimeFormat::Milliseconds,
        "ns" | "nanoseconds" => time_fn::TimeFormat::Nanoseconds,
        _ => time_fn::TimeFormat::Seconds,
    };
    time_fn::attribute(fmt, &input.into()).into()
}

/// Trim whitespace from the right of a string literal on each line
#[proc_macro]
pub fn trim_lines(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let literal = parse_macro_input!(input as LitStr);

    trim_lines::trim_lines(&literal, &trim_lines::Alignment::None).into()
}

/// Trim whitespace from the left and right of a string literal on each line
#[proc_macro]
pub fn rtrim_lines(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let literal = parse_macro_input!(input as LitStr);

    trim_lines::trim_lines(&literal, &trim_lines::Alignment::Right).into()
}

/// Trim whitespace from the left of a string literal on each line
#[proc_macro]
pub fn ltrim_lines(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let literal = parse_macro_input!(input as LitStr);

    trim_lines::trim_lines(&literal, &trim_lines::Alignment::Left).into()
}

/// Creates a [`SizedString`] from a string literal
///
/// # Examples
///
/// ```rust
/// let s = sized_string!("Hello, World!");
/// ```
#[proc_macro]
pub fn sized_string(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    sized_string::sized_string(&syn::parse_macro_input!(input as LitStr)).into()
}
