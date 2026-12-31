//! Safe runtime handle table for the first generated-code ABI increment.
//!
//! ABI v1 uses integer handles rather than pointers. This keeps all Rust
//! allocator and collection layouts private, works with the workspace's
//! `unsafe_code = "forbid"` policy, and makes stale/double-drop errors
//! detectable. A later native linking step can call these functions through a
//! runtime shim without exposing raw Rust pointers to generated code.

use std::sync::{Mutex, OnceLock};

use crate::{RuntimeError, Value};

/// Version of the integer-handle ABI contract.
pub const HERTZ_RUNTIME_ABI_VERSION: u32 = 1;

/// Opaque 64-bit string handle passed in Hertz-generated code as an integer.
/// Zero is reserved as an invalid/null handle.
pub type HzStringHandle = u64;

/// Opaque generation-checked handle for an owned runtime value.
pub type HzValueHandle = u64;

#[derive(Default)]
struct ValueTable {
    slots: Vec<Option<Value>>,
    generations: Vec<u32>,
    free: Vec<u32>,
}

impl ValueTable {
    fn insert(&mut self, value: Value) -> Result<HzValueHandle, RuntimeError> {
        let index = if let Some(index) = self.free.pop() {
            index
        } else {
            let index = u32::try_from(self.slots.len()).map_err(|_| RuntimeError::OverflowError)?;
            self.slots.push(None);
            self.generations.push(0);
            index
        };
        let generation = self.generations[index as usize];
        self.slots[index as usize] = Some(value);
        Ok(pack_handle(index, generation))
    }

    fn get(&self, handle: HzValueHandle) -> Result<&Value, RuntimeError> {
        let (index, generation) = unpack_handle(handle)?;
        if self.generations.get(index) != Some(&generation) {
            return Err(RuntimeError::ValueError(
                "stale or invalid value handle".into(),
            ));
        }
        self.slots
            .get(index)
            .and_then(Option::as_ref)
            .ok_or_else(|| RuntimeError::ValueError("stale or invalid value handle".into()))
    }

    fn get_mut(&mut self, handle: HzValueHandle) -> Result<&mut Value, RuntimeError> {
        let (index, generation) = unpack_handle(handle)?;
        if self.generations.get(index) != Some(&generation) {
            return Err(RuntimeError::ValueError(
                "stale or invalid value handle".into(),
            ));
        }
        self.slots
            .get_mut(index)
            .and_then(Option::as_mut)
            .ok_or_else(|| RuntimeError::ValueError("stale or invalid value handle".into()))
    }

    fn remove(&mut self, handle: HzValueHandle) -> Result<Value, RuntimeError> {
        let (index, generation) = unpack_handle(handle)?;
        if self.generations.get(index) != Some(&generation) {
            return Err(RuntimeError::ValueError(
                "stale or invalid value handle".into(),
            ));
        }
        let value = self
            .slots
            .get_mut(index)
            .and_then(Option::take)
            .ok_or_else(|| RuntimeError::ValueError("stale or invalid value handle".into()))?;
        self.generations[index] = self.generations[index]
            .checked_add(1)
            .ok_or(RuntimeError::OverflowError)?;
        self.free
            .push(u32::try_from(index).map_err(|_| RuntimeError::OverflowError)?);
        Ok(value)
    }
}

fn value_table() -> &'static Mutex<ValueTable> {
    static TABLE: OnceLock<Mutex<ValueTable>> = OnceLock::new();
    TABLE.get_or_init(|| Mutex::new(ValueTable::default()))
}

/// Allocate an owned runtime value and return its opaque generation-checked handle.
///
/// # Errors
/// Returns an error if the table is poisoned or cannot allocate another handle.
pub fn value_new(value: Value) -> Result<HzValueHandle, RuntimeError> {
    value_table()
        .lock()
        .map_err(|_| RuntimeError::ValueError("runtime value table is poisoned".into()))?
        .insert(value)
}

/// Inspect an owned value through a shared borrow without cloning or consuming it.
///
/// # Errors
/// Returns an error for a null, stale, destroyed or unknown handle.
pub fn value_with<R>(
    handle: HzValueHandle,
    read: impl FnOnce(&Value) -> R,
) -> Result<R, RuntimeError> {
    let guard = value_table()
        .lock()
        .map_err(|_| RuntimeError::ValueError("runtime value table is poisoned".into()))?;
    Ok(read(guard.get(handle)?))
}

/// Mutate an owned value through an exclusive borrow.
///
/// # Errors
/// Returns an error for a null, stale, destroyed or unknown handle.
pub fn value_with_mut<R>(
    handle: HzValueHandle,
    mutate: impl FnOnce(&mut Value) -> R,
) -> Result<R, RuntimeError> {
    let mut guard = value_table()
        .lock()
        .map_err(|_| RuntimeError::ValueError("runtime value table is poisoned".into()))?;
    Ok(mutate(guard.get_mut(handle)?))
}

/// Transfer ownership of a value out of the handle table.
///
/// # Errors
/// Returns an error for a null, stale, destroyed or unknown handle.
pub fn value_take(handle: HzValueHandle) -> Result<Value, RuntimeError> {
    value_table()
        .lock()
        .map_err(|_| RuntimeError::ValueError("runtime value table is poisoned".into()))?
        .remove(handle)
}

/// Destroy an owned value handle exactly once.
///
/// # Errors
/// Returns an error for a null, stale, destroyed or unknown handle.
pub fn value_drop(handle: HzValueHandle) -> Result<(), RuntimeError> {
    value_table()
        .lock()
        .map_err(|_| RuntimeError::ValueError("runtime value table is poisoned".into()))?
        .remove(handle)?;
    Ok(())
}

#[derive(Default)]
struct StringTable {
    slots: Vec<Option<String>>,
    generations: Vec<u32>,
    free: Vec<u32>,
}

impl StringTable {
    fn insert(&mut self, value: String) -> Result<HzStringHandle, RuntimeError> {
        let index = if let Some(index) = self.free.pop() {
            index
        } else {
            let index = u32::try_from(self.slots.len()).map_err(|_| RuntimeError::OverflowError)?;
            self.slots.push(None);
            self.generations.push(0);
            index
        };
        let generation = self.generations[index as usize];
        self.slots[index as usize] = Some(value);
        Ok(pack_handle(index, generation))
    }

    fn get(&self, handle: HzStringHandle) -> Result<&str, RuntimeError> {
        let (index, generation) = unpack_handle(handle)?;
        if self.generations.get(index) != Some(&generation) {
            return Err(RuntimeError::ValueError(
                "stale or invalid string handle".into(),
            ));
        }
        self.slots
            .get(index)
            .and_then(Option::as_deref)
            .ok_or_else(|| RuntimeError::ValueError("stale or invalid string handle".into()))
    }

    fn remove(&mut self, handle: HzStringHandle) -> Result<String, RuntimeError> {
        let (index, generation) = unpack_handle(handle)?;
        if self.generations.get(index) != Some(&generation) {
            return Err(RuntimeError::ValueError(
                "stale or invalid string handle".into(),
            ));
        }
        let value = self
            .slots
            .get_mut(index)
            .and_then(Option::take)
            .ok_or_else(|| RuntimeError::ValueError("stale or invalid string handle".into()))?;
        self.generations[index] = self.generations[index]
            .checked_add(1)
            .ok_or(RuntimeError::OverflowError)?;
        self.free
            .push(u32::try_from(index).map_err(|_| RuntimeError::OverflowError)?);
        Ok(value)
    }
}

fn pack_handle(index: u32, generation: u32) -> HzStringHandle {
    (u64::from(generation) << 32) | (u64::from(index) + 1)
}

fn unpack_handle(handle: HzStringHandle) -> Result<(usize, u32), RuntimeError> {
    let low =
        u32::try_from(handle & u64::from(u32::MAX)).map_err(|_| RuntimeError::OverflowError)?;
    if low == 0 {
        return Err(RuntimeError::ValueError("null string handle".into()));
    }
    let index = usize::try_from(low - 1).map_err(|_| RuntimeError::OverflowError)?;
    let generation = u32::try_from(handle >> 32).map_err(|_| RuntimeError::OverflowError)?;
    Ok((index, generation))
}

fn table() -> &'static Mutex<StringTable> {
    static TABLE: OnceLock<Mutex<StringTable>> = OnceLock::new();
    TABLE.get_or_init(|| Mutex::new(StringTable::default()))
}

/// Report the runtime ABI version.
#[must_use]
pub const fn runtime_abi_version() -> u32 {
    HERTZ_RUNTIME_ABI_VERSION
}

/// Allocate an owned string and return a generation-checked integer handle.
///
/// # Errors
/// Returns a runtime error if the handle table cannot allocate another slot.
pub fn string_new(value: impl Into<String>) -> Result<HzStringHandle, RuntimeError> {
    table()
        .lock()
        .map_err(|_| RuntimeError::ValueError("runtime string table is poisoned".into()))?
        .insert(value.into())
}

/// Read a string through a borrowed view. The value is not cloned or consumed.
///
/// # Errors
/// Returns an error for null, stale, destroyed or unknown handles.
pub fn string_with<R>(
    handle: HzStringHandle,
    read: impl FnOnce(&str) -> R,
) -> Result<R, RuntimeError> {
    let guard = table()
        .lock()
        .map_err(|_| RuntimeError::ValueError("runtime string table is poisoned".into()))?;
    Ok(read(guard.get(handle)?))
}

/// Return the UTF-8 byte length of a live string handle.
///
/// # Errors
/// Returns an error for null, stale, destroyed or unknown handles.
pub fn string_len(handle: HzStringHandle) -> Result<usize, RuntimeError> {
    string_with(handle, str::len)
}

/// Consume a handle and transfer its String allocation into a Hertz Value.
///
/// # Errors
/// Returns an error for null, stale, destroyed or unknown handles.
pub fn string_into_value(handle: HzStringHandle) -> Result<Value, RuntimeError> {
    let value = table()
        .lock()
        .map_err(|_| RuntimeError::ValueError("runtime string table is poisoned".into()))?
        .remove(handle)?;
    Ok(Value::Str(value))
}

/// Explicitly destroy an owned string handle.
///
/// # Errors
/// Returns an error for null, stale, destroyed or unknown handles.
pub fn string_drop(handle: HzStringHandle) -> Result<(), RuntimeError> {
    table()
        .lock()
        .map_err(|_| RuntimeError::ValueError("runtime string table is poisoned".into()))?
        .remove(handle)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_stable_abi_version() {
        assert_eq!(runtime_abi_version(), 1);
    }

    #[test]
    fn creates_borrows_and_consumes_unicode_string() {
        let handle = string_new("Hertz λ").expect("handle");
        assert_eq!(string_len(handle), Ok("Hertz λ".len()));
        assert_eq!(string_with(handle, str::to_owned), Ok("Hertz λ".to_owned()));
        assert_eq!(string_into_value(handle), Ok(Value::Str("Hertz λ".into())));
        assert!(
            string_len(handle).is_err(),
            "consumed handles must be invalid"
        );
    }

    #[test]
    fn rejects_null_unknown_and_stale_handles() {
        assert!(string_len(0).is_err());
        assert!(string_len(u64::MAX).is_err());
        let handle = string_new("temporary").expect("handle");
        string_drop(handle).expect("drop");
        assert!(string_with(handle, str::to_owned).is_err());
        assert!(string_drop(handle).is_err(), "double drop must fail safely");
    }

    #[test]
    fn reuses_slots_without_reviving_stale_handles() {
        let first = string_new("first").expect("first");
        string_drop(first).expect("drop first");
        let second = string_new("second").expect("second");
        assert_ne!(first, second);
        assert!(string_len(first).is_err());
        assert_eq!(string_with(second, str::to_owned), Ok("second".into()));
        string_drop(second).expect("drop second");
    }

    #[test]
    fn zero_length_string_is_a_valid_owned_value() {
        let handle = string_new("").expect("empty string handle");
        assert_eq!(string_len(handle), Ok(0));
        assert_eq!(string_with(handle, str::to_owned), Ok(String::new()));
        string_drop(handle).expect("drop empty");
    }

    #[test]
    fn generic_value_handle_supports_shared_and_mutable_borrows() {
        let handle = value_new(Value::List(vec![Value::Int(1)])).expect("value handle");
        assert_eq!(value_with(handle, Value::type_name), Ok("list"));
        value_with_mut(handle, |value| {
            value.as_list_mut().expect("list").push(Value::Int(2));
        })
        .expect("mutable access");
        assert_eq!(
            value_with(handle, |value| value.as_list().expect("list").len()),
            Ok(2)
        );
        assert_eq!(
            value_take(handle),
            Ok(Value::List(vec![Value::Int(1), Value::Int(2)]))
        );
        assert!(
            value_with(handle, Value::type_name).is_err(),
            "taken handle must be stale"
        );
    }

    #[test]
    fn generic_value_handle_rejects_double_drop_and_reuse_of_stale_handle() {
        let first = value_new(Value::Str("owned".into())).expect("first handle");
        value_drop(first).expect("first drop");
        assert!(value_drop(first).is_err(), "double drop must fail");
        let second = value_new(Value::Int(7)).expect("second handle");
        assert_ne!(first, second);
        assert!(value_with(first, Value::type_name).is_err());
        value_drop(second).expect("second drop");
    }
}
