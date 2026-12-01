//! Call arguments written as `type:value` strings, for example `u32:1`,
//! `i128:1_000_000`, `symbol:hello` or `@alice`.

use std::collections::HashMap;

use soroban_sdk::{Address, Bytes, Env, IntoVal, String as SorobanString, Symbol, Val};
use thiserror::Error;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Arg {
    U32(u32),
    I32(i32),
    U64(u64),
    I64(i64),
    U128(u128),
    I128(i128),
    Bool(bool),
    Symbol(String),
    Str(String),
    Bytes(Vec<u8>),
    /// A named account, token or contract from the scenario.
    Address(String),
    Void,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ArgError {
    #[error("`{0}` has no type; write it as type:value, for example u32:1 (types: {TYPES})")]
    MissingType(String),
    #[error("unknown argument type `{0}` (types: {TYPES})")]
    UnknownType(String),
    #[error("`{value}` is not a valid {ty}")]
    InvalidValue { ty: &'static str, value: String },
    #[error("`{0}` is not a valid symbol: use at most 32 of a-z, A-Z, 0-9 and _")]
    InvalidSymbol(String),
    #[error("no account, token or contract named `{0}` in the scenario")]
    UnknownName(String),
}

const TYPES: &str = "u32, i32, u64, i64, u128, i128, bool, symbol, string, bytes, address, void";

fn number<T: std::str::FromStr>(ty: &'static str, value: &str) -> Result<T, ArgError> {
    value
        .replace('_', "")
        .parse()
        .map_err(|_| ArgError::InvalidValue {
            ty,
            value: value.into(),
        })
}

pub fn is_symbol(s: &str) -> bool {
    s.len() <= 32 && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn hex(value: &str) -> Result<Vec<u8>, ArgError> {
    let digits = value.strip_prefix("0x").unwrap_or(value);
    let invalid = || ArgError::InvalidValue {
        ty: "bytes",
        value: value.into(),
    };
    if !digits.len().is_multiple_of(2) {
        return Err(invalid());
    }
    (0..digits.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&digits[i..i + 2], 16).map_err(|_| invalid()))
        .collect()
}

/// Parses one argument. `@name` is shorthand for `address:@name`.
pub fn parse_arg(text: &str) -> Result<Arg, ArgError> {
    if let Some(name) = text.strip_prefix('@') {
        return Ok(Arg::Address(name.into()));
    }
    if text == "void" {
        return Ok(Arg::Void);
    }
    let (ty, value) = text
        .split_once(':')
        .ok_or_else(|| ArgError::MissingType(text.into()))?;
    Ok(match ty {
        "u32" => Arg::U32(number("u32", value)?),
        "i32" => Arg::I32(number("i32", value)?),
        "u64" => Arg::U64(number("u64", value)?),
        "i64" => Arg::I64(number("i64", value)?),
        "u128" => Arg::U128(number("u128", value)?),
        "i128" => Arg::I128(number("i128", value)?),
        "bool" => match value {
            "true" => Arg::Bool(true),
            "false" => Arg::Bool(false),
            _ => {
                return Err(ArgError::InvalidValue {
                    ty: "bool",
                    value: value.into(),
                })
            }
        },
        "symbol" if is_symbol(value) => Arg::Symbol(value.into()),
        "symbol" => return Err(ArgError::InvalidSymbol(value.into())),
        "string" => Arg::Str(value.into()),
        "bytes" => Arg::Bytes(hex(value)?),
        "address" => Arg::Address(value.strip_prefix('@').unwrap_or(value).into()),
        other => return Err(ArgError::UnknownType(other.into())),
    })
}

impl Arg {
    /// The names this argument refers to, so a scenario can be checked
    /// before anything runs.
    pub fn name(&self) -> Option<&str> {
        match self {
            Arg::Address(name) => Some(name),
            _ => None,
        }
    }

    pub fn to_val(&self, env: &Env, names: &HashMap<String, Address>) -> Result<Val, ArgError> {
        Ok(match self {
            Arg::U32(v) => v.into_val(env),
            Arg::I32(v) => v.into_val(env),
            Arg::U64(v) => v.into_val(env),
            Arg::I64(v) => v.into_val(env),
            Arg::U128(v) => v.into_val(env),
            Arg::I128(v) => v.into_val(env),
            Arg::Bool(v) => v.into_val(env),
            Arg::Symbol(s) => Symbol::new(env, s).into_val(env),
            Arg::Str(s) => SorobanString::from_str(env, s).into_val(env),
            Arg::Bytes(b) => Bytes::from_slice(env, b).into_val(env),
            Arg::Address(name) => names
                .get(name)
                .ok_or_else(|| ArgError::UnknownName(name.clone()))?
                .into_val(env),
            Arg::Void => ().into_val(env),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::{
        testutils::{Address as _, EnvTestConfig},
        TryFromVal,
    };

    #[test]
    fn parses_every_type() {
        assert_eq!(parse_arg("u32:7"), Ok(Arg::U32(7)));
        assert_eq!(parse_arg("i32:-7"), Ok(Arg::I32(-7)));
        assert_eq!(parse_arg("u64:1_000"), Ok(Arg::U64(1_000)));
        assert_eq!(parse_arg("i64:-1"), Ok(Arg::I64(-1)));
        assert_eq!(parse_arg("u128:5"), Ok(Arg::U128(5)));
        assert_eq!(parse_arg("i128:10_000_000"), Ok(Arg::I128(10_000_000)));
        assert_eq!(parse_arg("bool:true"), Ok(Arg::Bool(true)));
        assert_eq!(
            parse_arg("symbol:hello_1"),
            Ok(Arg::Symbol("hello_1".into()))
        );
        assert_eq!(parse_arg("string:a b:c"), Ok(Arg::Str("a b:c".into())));
        assert_eq!(parse_arg("bytes:0xdead"), Ok(Arg::Bytes(vec![0xde, 0xad])));
        assert_eq!(
            parse_arg("address:@alice"),
            Ok(Arg::Address("alice".into()))
        );
        assert_eq!(parse_arg("@alice"), Ok(Arg::Address("alice".into())));
        assert_eq!(parse_arg("void"), Ok(Arg::Void));
    }

    #[test]
    fn rejects_bad_input() {
        assert_eq!(parse_arg("7"), Err(ArgError::MissingType("7".into())));
        assert_eq!(parse_arg("f64:1"), Err(ArgError::UnknownType("f64".into())));
        assert!(matches!(
            parse_arg("u32:-1"),
            Err(ArgError::InvalidValue { .. })
        ));
        assert!(matches!(
            parse_arg("bool:yes"),
            Err(ArgError::InvalidValue { .. })
        ));
        assert!(matches!(
            parse_arg("bytes:abc"),
            Err(ArgError::InvalidValue { .. })
        ));
        assert_eq!(
            parse_arg("symbol:has space"),
            Err(ArgError::InvalidSymbol("has space".into()))
        );
        assert!(matches!(
            parse_arg(&format!("symbol:{}", "a".repeat(33))),
            Err(ArgError::InvalidSymbol(_))
        ));
    }

    #[test]
    fn converts_to_host_values() {
        let env = Env::new_with_config(EnvTestConfig {
            capture_snapshot_at_drop: false,
        });
        let alice = Address::generate(&env);
        let names = HashMap::from([("alice".to_string(), alice.clone())]);

        let v = Arg::I128(42).to_val(&env, &names).unwrap();
        assert_eq!(i128::try_from_val(&env, &v).unwrap(), 42);
        let v = Arg::Address("alice".into()).to_val(&env, &names).unwrap();
        assert_eq!(Address::try_from_val(&env, &v).unwrap(), alice);
        assert!(matches!(
            Arg::Address("bob".into()).to_val(&env, &names),
            Err(ArgError::UnknownName(name)) if name == "bob"
        ));
    }
}
