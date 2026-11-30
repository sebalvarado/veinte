use std::fmt;
use std::str::FromStr;

use crate::InvalidValue;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LlaveType {
    Celular,
    Identificacion,
    Correo,
    Alfanumerico,
}

impl LlaveType {
    pub const ALL: [Self; 4] = [Self::Celular, Self::Identificacion, Self::Correo, Self::Alfanumerico];

    pub const fn code(self) -> &'static str {
        match self {
            Self::Celular => "0001",
            Self::Identificacion => "0002",
            Self::Correo => "0003",
            Self::Alfanumerico => "0004",
        }
    }

    /// Catálogo Operacional §3.1, Tabla 1, column TIPO DE LLAVE. [`Llave`] checks the format of each type.
    pub const fn description(self) -> &'static str {
        match self {
            Self::Celular => "número del celular",
            Self::Identificacion => "número de identificación",
            Self::Correo => "correo electrónico",
            Self::Alfanumerico => "alfanumérico",
        }
    }
}

impl FromStr for LlaveType {
    type Err = InvalidValue;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::ALL.into_iter().find(|t| t.code() == s).ok_or(InvalidValue::new("LlaveType", "a listed llave type code"))
    }
}

impl fmt::Display for LlaveType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// A llave value in the format Catálogo Operacional §3.1, Tabla 1 gives for its type:
///
/// - 0001 celular: 10 characters. [assumption] They are ASCII digits.
/// - 0002 identificación: numeric, 10 (cédula) to 13 (RUC) characters; a passport is not a llave.
///   The check digit is not in Tabla 1 and is not checked.
/// - 0003 correo: up to 250 characters, with `@` and a valid domain after it. [assumption] The value
///   is printable ASCII with exactly one `@` and a non-empty part before it. The domain is a
///   hostname (RFC 1123 §2.1): two or more labels of 1 to 63 letters, digits or hyphens, none
///   starting or ending with a hyphen, and a last label that is not all digits.
/// - 0004 alfanumérico: up to 20 characters. [assumption] 1 to 20 ASCII letters or digits.
///
/// The value is kept exactly as given: no trimming, no case folding.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Llave {
    kind: LlaveType,
    value: Box<str>,
}

impl Llave {
    pub fn new(kind: LlaveType, value: &str) -> Result<Self, InvalidValue> {
        let digits = |range: std::ops::RangeInclusive<usize>| {
            range.contains(&value.len()) && value.bytes().all(|b| b.is_ascii_digit())
        };
        let (valid, rule) = match kind {
            LlaveType::Celular => (digits(10..=10), "0001 celular: 10 ASCII digits"),
            LlaveType::Identificacion => (digits(10..=13), "0002 identificación: 10 to 13 ASCII digits"),
            LlaveType::Correo => {
                (correo(value), "0003 correo: up to 250 printable ASCII characters, one @, and a hostname after it")
            }
            LlaveType::Alfanumerico => (
                (1..=20).contains(&value.len()) && value.bytes().all(|b| b.is_ascii_alphanumeric()),
                "0004 alfanumérico: 1 to 20 ASCII letters or digits",
            ),
        };
        if !valid {
            return Err(InvalidValue::new("Llave", rule));
        }
        Ok(Self { kind, value: value.into() })
    }

    pub fn kind(&self) -> LlaveType {
        self.kind
    }

    pub fn as_str(&self) -> &str {
        &self.value
    }
}

fn correo(value: &str) -> bool {
    let Some((local, domain)) = value.split_once('@') else { return false };
    let label = |l: &str| {
        (1..=63).contains(&l.len())
            && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            && !l.starts_with('-')
            && !l.ends_with('-')
    };
    let labels: Vec<_> = domain.split('.').collect();
    value.len() <= 250
        && value.bytes().all(|b| b.is_ascii_graphic())
        && !local.is_empty()
        && !domain.contains('@')
        && labels.len() >= 2
        && labels.iter().all(|l| label(l))
        && !labels[labels.len() - 1].bytes().all(|b| b.is_ascii_digit())
}

impl fmt::Display for Llave {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.value)
    }
}

impl fmt::Debug for Llave {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Llave({}, {})", self.kind, self.value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn codes_match_tabla_1() {
        let codes: Vec<_> = LlaveType::ALL.iter().map(|t| t.code()).collect();
        assert_eq!(codes, ["0001", "0002", "0003", "0004"]);
        for t in LlaveType::ALL {
            assert_eq!(t.code().parse(), Ok(t));
        }
        assert!("0005".parse::<LlaveType>().is_err());
    }

    #[test]
    fn celular_is_tabla_1() {
        assert_eq!(LlaveType::Celular.description(), "número del celular");
    }

    #[test]
    fn identificacion_is_tabla_1() {
        assert_eq!(LlaveType::Identificacion.description(), "número de identificación");
    }

    #[test]
    fn correo_is_tabla_1() {
        assert_eq!(LlaveType::Correo.description(), "correo electrónico");
    }

    #[test]
    fn alfanumerico_is_tabla_1() {
        assert_eq!(LlaveType::Alfanumerico.description(), "alfanumérico");
    }

    fn accepts(kind: LlaveType, value: &str) -> bool {
        Llave::new(kind, value).is_ok()
    }

    #[test]
    fn keeps_the_value_and_its_type() {
        let llave = Llave::new(LlaveType::Correo, "Persona.Uno@Example.com").unwrap();
        assert_eq!(llave.kind(), LlaveType::Correo);
        assert_eq!(llave.as_str(), "Persona.Uno@Example.com");
        assert_eq!(llave.to_string(), "Persona.Uno@Example.com");
    }

    #[test]
    fn celular_is_10_digits() {
        // Catálogo Operacional §3.1, Tabla 1: 10 characters. [assumption] digits.
        assert!(accepts(LlaveType::Celular, "0900000000"));
        for value in ["", "090000000", "09000000000", "09000000a0", " 0900000000", "+593900000"] {
            assert!(!accepts(LlaveType::Celular, value), "{value:?} accepted");
        }
    }

    #[test]
    fn identificacion_is_a_cedula_or_a_ruc() {
        // Catálogo Operacional §3.1, Tabla 1: numeric, 10 (cédula) to 13 (RUC), no passport.
        for value in ["0000000000", "0000000000001"] {
            assert!(accepts(LlaveType::Identificacion, value), "{value:?} refused");
        }
        for value in ["", "000000000", "00000000000001", "A000000000", "AB1234567", "000000000-1"] {
            assert!(!accepts(LlaveType::Identificacion, value), "{value:?} accepted");
        }
    }

    #[test]
    fn correo_needs_an_at_and_a_hostname() {
        // Catálogo Operacional §3.1, Tabla 1: up to 250 characters, @ and a valid domain.
        for value in ["persona@example.com", "a@b.co", "p+pagos@sub.example-uno.com", "p@xn--80ak6aa92e.com"] {
            assert!(accepts(LlaveType::Correo, value), "{value:?} refused");
        }
        for value in [
            "",
            "persona",
            "persona@",
            "@example.com",
            "persona@example",
            "persona@@example.com",
            "per@sona@example.com",
            "persona@.example.com",
            "persona@example.com.",
            "persona@example..com",
            "persona@-example.com",
            "persona@example-.com",
            "persona@exa_mple.com",
            "persona@192.168.0.1",
            "persona@[192.168.0.1]",
            "per sona@example.com",
            "persona@exámple.com",
        ] {
            assert!(!accepts(LlaveType::Correo, value), "{value:?} accepted");
        }
    }

    #[test]
    fn correo_is_at_most_250_characters() {
        let domain = format!("{}.{}.{}.com", "a".repeat(63), "b".repeat(63), "c".repeat(63));
        let at_limit = format!("{}@{domain}", "p".repeat(250 - 1 - domain.len()));
        assert_eq!(at_limit.len(), 250);
        assert!(accepts(LlaveType::Correo, &at_limit));
        assert!(!accepts(LlaveType::Correo, &format!("p{at_limit}")));
        assert!(!accepts(LlaveType::Correo, &format!("p@{}.com", "a".repeat(64))));
    }

    #[test]
    fn alfanumerico_is_up_to_20_letters_or_digits() {
        // Catálogo Operacional §3.1, Tabla 1: up to 20 characters. [assumption] ASCII letters or digits.
        for value in ["a", "Tienda2026", "ABCDEFGHIJ0123456789"] {
            assert!(accepts(LlaveType::Alfanumerico, value), "{value:?} refused");
        }
        for value in ["", "ABCDEFGHIJ01234567890", "tienda-uno", "tienda uno", "tiendaño"] {
            assert!(!accepts(LlaveType::Alfanumerico, value), "{value:?} accepted");
        }
    }

    #[test]
    fn a_value_is_checked_against_its_own_type() {
        assert!(accepts(LlaveType::Identificacion, "0900000000"));
        assert!(!accepts(LlaveType::Celular, "0000000000001"));
        assert!(!accepts(LlaveType::Alfanumerico, "persona@example.com"));
        assert_eq!(Llave::new(LlaveType::Correo, "persona").unwrap_err().kind(), "Llave");
    }

    fn kind() -> impl Strategy<Value = LlaveType> {
        prop::sample::select(LlaveType::ALL.to_vec())
    }

    proptest! {
        #[test]
        fn any_string_is_checked_without_panicking(kind in kind(), value in any::<String>()) {
            if let Ok(llave) = Llave::new(kind, &value) {
                prop_assert_eq!(llave.as_str(), value.as_str());
                prop_assert!(value.is_ascii() && (1..=250).contains(&value.len()));
            }
        }

        #[test]
        fn celular_accepts_any_10_digits(value in "[0-9]{10}") {
            prop_assert!(accepts(LlaveType::Celular, &value));
        }

        #[test]
        fn celular_refuses_other_lengths(value in "([0-9]{0,9}|[0-9]{11,20})") {
            prop_assert!(!accepts(LlaveType::Celular, &value));
        }

        #[test]
        fn identificacion_accepts_10_to_13_digits(value in "[0-9]{10,13}") {
            prop_assert!(accepts(LlaveType::Identificacion, &value));
        }

        #[test]
        fn identificacion_refuses_other_lengths(value in "([0-9]{0,9}|[0-9]{14,30})") {
            prop_assert!(!accepts(LlaveType::Identificacion, &value));
        }

        #[test]
        fn a_numeric_llave_refuses_a_non_digit(
            kind in prop::sample::select(vec![LlaveType::Celular, LlaveType::Identificacion]),
            digits in "[0-9]{10}",
            at in 0usize..10,
            other in "[^0-9]",
        ) {
            let value = format!("{}{other}{}", &digits[..at], &digits[at + 1..]);
            prop_assert!(!accepts(kind, &value));
        }

        #[test]
        fn correo_accepts_a_hostname_after_the_at(
            local in "[A-Za-z0-9._%+-]{1,64}",
            labels in prop::collection::vec("[A-Za-z0-9]([A-Za-z0-9-]{0,20}[A-Za-z0-9])?", 1..4),
            tld in "[A-Za-z]{2,10}",
        ) {
            let value = format!("{local}@{}.{tld}", labels.join("."));
            prop_assert!(accepts(LlaveType::Correo, &value));
        }

        #[test]
        fn correo_refuses_a_value_without_exactly_one_at(value in "[A-Za-z0-9.]{0,40}") {
            prop_assert!(!accepts(LlaveType::Correo, &value));
            let two = format!("a@{value}@example.com");
            prop_assert!(!accepts(LlaveType::Correo, &two));
        }

        #[test]
        fn correo_refuses_more_than_250_characters(local in "[a-z]{230,245}") {
            let value = format!("{local}@example.com");
            prop_assert_eq!(accepts(LlaveType::Correo, &value), value.len() <= 250);
        }

        #[test]
        fn alfanumerico_accepts_up_to_20_letters_or_digits(value in "[A-Za-z0-9]{1,20}") {
            prop_assert!(accepts(LlaveType::Alfanumerico, &value));
        }

        #[test]
        fn alfanumerico_refuses_more_than_20(value in "[A-Za-z0-9]{21,40}") {
            prop_assert!(!accepts(LlaveType::Alfanumerico, &value));
        }

        #[test]
        fn alfanumerico_refuses_any_other_character(
            head in "[A-Za-z0-9]{0,9}",
            other in "[^A-Za-z0-9]",
            tail in "[A-Za-z0-9]{0,9}",
        ) {
            let value = format!("{head}{other}{tail}");
            prop_assert!(!accepts(LlaveType::Alfanumerico, &value));
        }
    }
}
