//! State as [`Value`]s: how a store survives a restart, and how the dev
//! tools show and change it.

use super::Value;

/// Something the dev tools can save and load. `#[derive(ruvi::Store)]` and
/// `#[derive(ruvi::Item)]` write it; numbers, bools, text, `Option`, `Vec`
/// and arrays have it. A field of any other type is left out.
pub trait State {
    fn save(&self) -> Value;
    /// Takes what fits from `from`; what doesn't leaves `self` as it is.
    fn load(&mut self, from: &Value);
}

macro_rules! numbers {
    ($($t:ty)*) => {$(
        impl State for $t {
            fn save(&self) -> Value {
                Value::Num(self.to_string())
            }
            fn load(&mut self, from: &Value) {
                if let Value::Num(n) = from {
                    if let Ok(v) = n.parse() {
                        *self = v;
                    }
                }
            }
        }
    )*};
}
numbers!(i8 i16 i32 i64 i128 isize u8 u16 u32 u64 u128 usize);

macro_rules! floats {
    ($($t:ty)*) => {$(
        impl State for $t {
            fn save(&self) -> Value {
                Value::from(*self)
            }
            fn load(&mut self, from: &Value) {
                // NaN and infinity are saved as text.
                if let Value::Num(n) | Value::Text(n) = from {
                    if let Ok(v) = n.parse() {
                        *self = v;
                    }
                }
            }
        }
    )*};
}
floats!(f32 f64);

impl State for bool {
    fn save(&self) -> Value {
        Value::Bool(*self)
    }
    fn load(&mut self, from: &Value) {
        if let Value::Bool(b) = from {
            *self = *b;
        }
    }
}

impl State for String {
    fn save(&self) -> Value {
        Value::Text(self.clone())
    }
    fn load(&mut self, from: &Value) {
        if let Value::Text(s) = from {
            self.clone_from(s);
        }
    }
}

impl State for std::borrow::Cow<'static, str> {
    fn save(&self) -> Value {
        Value::Text(self.to_string())
    }
    fn load(&mut self, from: &Value) {
        if let Value::Text(s) = from {
            *self = s.clone().into();
        }
    }
}

impl<T: State + Default> State for Option<T> {
    fn save(&self) -> Value {
        self.as_ref().map_or(Value::Null, State::save)
    }
    fn load(&mut self, from: &Value) {
        match from {
            Value::Null => *self = None,
            v => self.get_or_insert_with(T::default).load(v),
        }
    }
}

/// A longer list than this isn't saved: copying it after every event would
/// hold up the app. Loading leaves it as the app made it.
const LONGEST: usize = 5_000;

impl<T: State + Default> State for Vec<T> {
    fn save(&self) -> Value {
        if self.len() > LONGEST {
            return Value::Text(format!("{} items, too many to keep", self.len()));
        }
        Value::List(self.iter().map(State::save).collect())
    }
    fn load(&mut self, from: &Value) {
        if let Value::List(l) = from {
            // The items that are here keep what isn't saved.
            self.resize_with(l.len(), T::default);
            for (item, v) in self.iter_mut().zip(l) {
                item.load(v);
            }
        }
    }
}

impl<T: State, const N: usize> State for [T; N] {
    fn save(&self) -> Value {
        Value::List(self.iter().map(State::save).collect())
    }
    fn load(&mut self, from: &Value) {
        for (item, v) in self.iter_mut().zip(from.items()) {
            item.load(v);
        }
    }
}

/// For the derives: `(&Field(&x)).save_field("x")` saves `x` if its type has
/// [`State`], and is `None` if not. Which one is picked by method lookup: it
/// tries `Kept` first, and `Skipped` takes one more reference.
#[doc(hidden)]
pub mod fields {
    use super::{State, Value};

    pub struct Field<'a, T>(pub &'a T);
    pub struct FieldMut<'a, T>(pub &'a mut T);

    pub trait Kept {
        fn save_field(&self, name: &str) -> Option<(String, Value)>;
    }
    impl<T: State> Kept for Field<'_, T> {
        fn save_field(&self, name: &str) -> Option<(String, Value)> {
            Some((name.to_string(), self.0.save()))
        }
    }

    pub trait Skipped {
        fn save_field(&self, name: &str) -> Option<(String, Value)>;
    }
    impl<T> Skipped for &Field<'_, T> {
        fn save_field(&self, _: &str) -> Option<(String, Value)> {
            None
        }
    }

    pub trait KeptMut {
        fn load_field(&mut self, from: &Value);
    }
    impl<T: State> KeptMut for FieldMut<'_, T> {
        fn load_field(&mut self, from: &Value) {
            self.0.load(from);
        }
    }

    pub trait SkippedMut {
        fn load_field(&mut self, from: &Value);
    }
    impl<T> SkippedMut for &mut FieldMut<'_, T> {
        fn load_field(&mut self, _: &Value) {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn there_and_back<T: State + Default>(v: T) -> T {
        let text = v.save().to_string();
        let mut out = T::default();
        out.load(&Value::parse(&text).expect("JSON"));
        out
    }

    #[test]
    fn values_come_back() {
        assert_eq!(there_and_back(0.1f32), 0.1);
        assert_eq!(there_and_back(u64::MAX), u64::MAX);
        assert!(there_and_back(f64::NAN).is_nan());
        assert_eq!(there_and_back(Some("x".to_string())), Some("x".into()));
        assert_eq!(there_and_back(vec![1, 2, 3]), [1, 2, 3]);
        assert_eq!(there_and_back([1.0f32, 2.0]), [1.0, 2.0]);
    }

    #[test]
    fn very_long_lists_are_left_alone() {
        let long = vec![1u32; LONGEST + 1];
        let saved = long.save();
        assert_eq!(saved.as_str(), Some("5001 items, too many to keep"));
        let mut other = vec![7u32];
        other.load(&saved);
        assert_eq!(other, [7]);
    }

    #[test]
    fn what_does_not_fit_is_left() {
        let mut n = 7u8;
        n.load(&Value::Num("300".into()));
        n.load(&Value::Text("x".into()));
        assert_eq!(n, 7);
    }

    /// Borrowed as in the derived code: that is what picks the right trait.
    #[allow(clippy::needless_borrow)]
    #[test]
    fn fields_without_state_are_skipped() {
        use fields::*;
        struct Handle;
        assert!((&Field(&Handle)).save_field("h").is_none());
        assert!((&Field(&1)).save_field("n").is_some());
        assert!((&Field(&vec![Handle])).save_field("v").is_none());
        let mut n = 1;
        (&mut FieldMut(&mut n)).load_field(&5.into());
        (&mut FieldMut(&mut Handle)).load_field(&5.into());
        assert_eq!(n, 5);
    }
}
