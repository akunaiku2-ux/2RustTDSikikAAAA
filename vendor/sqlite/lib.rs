//! A stand-in for the `sqlite` crate.
//!
//! `grammers-session` depends on `sqlite` unconditionally, but this app only
//! ever uses its file-based `TlSession`. The real crate links a second native
//! `sqlite3`, and cargo forbids two packages with `links = "sqlite3"` in one
//! graph — `rusqlite`'s bundled `libsqlite3-sys` already claims it. The
//! workspace patches this crate in so the unused native dependency stays out of
//! the build; see `docs/DEPENDENCY_POLICY.md` rule 4.
//!
//! Every operation fails with [`Error`]. Nothing in this workspace constructs a
//! `SqliteSession`, so the failure is unreachable; if that ever changes, the
//! error says so instead of silently using a second SQLite.

use std::fmt;
use std::marker::PhantomData;
use std::path::Path;

/// A value that could be bound to or read from a statement.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// Binary data.
    Binary(Vec<u8>),
    /// A floating-point number.
    Float(f64),
    /// An integer number.
    Integer(i64),
    /// A string.
    String(String),
    /// A null value.
    Null,
}

impl From<Vec<u8>> for Value {
    fn from(value: Vec<u8>) -> Self {
        Value::Binary(value)
    }
}

impl From<&[u8]> for Value {
    fn from(value: &[u8]) -> Self {
        Value::Binary(value.to_vec())
    }
}

impl From<f64> for Value {
    fn from(value: f64) -> Self {
        Value::Float(value)
    }
}

impl From<i64> for Value {
    fn from(value: i64) -> Self {
        Value::Integer(value)
    }
}

impl From<String> for Value {
    fn from(value: String) -> Self {
        Value::String(value)
    }
}

impl From<&str> for Value {
    fn from(value: &str) -> Self {
        Value::String(value.to_owned())
    }
}

impl From<()> for Value {
    fn from(_: ()) -> Self {
        Value::Null
    }
}

impl<T: Into<Value>> From<Option<T>> for Value {
    fn from(value: Option<T>) -> Self {
        match value {
            Some(value) => Value::from(value),
            None => Value::Null,
        }
    }
}

/// The state of a stepped statement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// A row is available.
    Row,
    /// The statement is exhausted.
    Done,
}

/// The stand-in is not a real database.
#[derive(Debug)]
pub struct Error;

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the sqlite session storage is not available in this build")
    }
}

impl std::error::Error for Error {}

/// A result from the stand-in.
pub type Result<T> = std::result::Result<T, Error>;

/// A connection. Only exists so the unused `grammers-session` storage compiles.
pub struct Connection {
    _private: (),
}

impl Connection {
    /// Always fails.
    pub fn open<T: AsRef<Path>>(_path: T) -> Result<Connection> {
        Err(Error)
    }

    /// Always fails.
    pub fn execute<T: AsRef<str>>(&self, _statement: T) -> Result<()> {
        Err(Error)
    }

    /// Always fails.
    pub fn prepare<T: AsRef<str>>(&self, _statement: T) -> Result<Statement<'_>> {
        Err(Error)
    }
}

/// A prepared statement. Only exists so the unused storage compiles.
pub struct Statement<'l> {
    _lifetime: PhantomData<&'l ()>,
}

impl<'l> Statement<'l> {
    /// Always fails.
    pub fn bind<T: Bindable>(&mut self, _value: T) -> Result<()> {
        Err(Error)
    }

    /// Always fails.
    pub fn next(&mut self) -> Result<State> {
        Err(Error)
    }

    /// Always fails.
    pub fn read<T, U>(&self, _index: U) -> Result<T>
    where
        T: ReadableWithIndex,
        U: ColumnIndex,
    {
        Err(Error)
    }
}

/// A value that can be bound to a statement.
pub trait Bindable {
    /// Bind the value.
    fn bind(self, _: &mut Statement) -> Result<()>;
}

/// A value that can be bound to a statement by parameter index.
pub trait BindableWithIndex {
    /// Bind the value at `index`.
    fn bind<T: ParameterIndex>(self, _: &mut Statement, _: T) -> Result<()>;
}

/// A column index.
pub trait ColumnIndex: Copy + fmt::Debug {
    /// Resolve the index to an ordinal.
    fn index(self, _: &Statement) -> Result<usize>;
}

/// A parameter index.
pub trait ParameterIndex: Copy + fmt::Debug {
    /// Resolve the index to an ordinal.
    fn index(self, _: &Statement) -> Result<usize>;
}

/// A value that can be read from a column.
pub trait ReadableWithIndex: Sized {
    /// Read the value at `index`.
    fn read<T: ColumnIndex>(_: &Statement, _: T) -> Result<Self>;
}

impl<T, U> Bindable for (T, U)
where
    T: ParameterIndex,
    U: BindableWithIndex,
{
    fn bind(self, _: &mut Statement) -> Result<()> {
        Err(Error)
    }
}

impl<T> Bindable for &[T]
where
    T: BindableWithIndex + Clone,
{
    fn bind(self, _: &mut Statement) -> Result<()> {
        Err(Error)
    }
}

impl<T, U> Bindable for &[(T, U)]
where
    T: ParameterIndex,
    U: BindableWithIndex + Clone,
{
    fn bind(self, _: &mut Statement) -> Result<()> {
        Err(Error)
    }
}

impl BindableWithIndex for &[u8] {
    fn bind<T: ParameterIndex>(self, _: &mut Statement, _: T) -> Result<()> {
        Err(Error)
    }
}

impl BindableWithIndex for f64 {
    fn bind<T: ParameterIndex>(self, _: &mut Statement, _: T) -> Result<()> {
        Err(Error)
    }
}

impl BindableWithIndex for i64 {
    fn bind<T: ParameterIndex>(self, _: &mut Statement, _: T) -> Result<()> {
        Err(Error)
    }
}

impl BindableWithIndex for &str {
    fn bind<T: ParameterIndex>(self, _: &mut Statement, _: T) -> Result<()> {
        Err(Error)
    }
}

impl BindableWithIndex for () {
    fn bind<T: ParameterIndex>(self, _: &mut Statement, _: T) -> Result<()> {
        Err(Error)
    }
}

impl BindableWithIndex for Value {
    fn bind<T: ParameterIndex>(self, _: &mut Statement, _: T) -> Result<()> {
        Err(Error)
    }
}

impl BindableWithIndex for &Value {
    fn bind<T: ParameterIndex>(self, _: &mut Statement, _: T) -> Result<()> {
        Err(Error)
    }
}

impl<T: BindableWithIndex> BindableWithIndex for Option<T> {
    fn bind<U: ParameterIndex>(self, _: &mut Statement, _: U) -> Result<()> {
        Err(Error)
    }
}

impl<T: BindableWithIndex + Clone> BindableWithIndex for &Option<T> {
    fn bind<U: ParameterIndex>(self, _: &mut Statement, _: U) -> Result<()> {
        Err(Error)
    }
}

impl ColumnIndex for &str {
    fn index(self, _: &Statement) -> Result<usize> {
        Err(Error)
    }
}

impl ColumnIndex for usize {
    fn index(self, _: &Statement) -> Result<usize> {
        Err(Error)
    }
}

impl ParameterIndex for &str {
    fn index(self, _: &Statement) -> Result<usize> {
        Err(Error)
    }
}

impl ParameterIndex for usize {
    fn index(self, _: &Statement) -> Result<usize> {
        Err(Error)
    }
}

impl ReadableWithIndex for Vec<u8> {
    fn read<T: ColumnIndex>(_: &Statement, _: T) -> Result<Self> {
        Err(Error)
    }
}

impl ReadableWithIndex for f64 {
    fn read<T: ColumnIndex>(_: &Statement, _: T) -> Result<Self> {
        Err(Error)
    }
}

impl ReadableWithIndex for i64 {
    fn read<T: ColumnIndex>(_: &Statement, _: T) -> Result<Self> {
        Err(Error)
    }
}

impl ReadableWithIndex for String {
    fn read<T: ColumnIndex>(_: &Statement, _: T) -> Result<Self> {
        Err(Error)
    }
}

impl ReadableWithIndex for Value {
    fn read<T: ColumnIndex>(_: &Statement, _: T) -> Result<Self> {
        Err(Error)
    }
}

impl<T: ReadableWithIndex> ReadableWithIndex for Option<T> {
    fn read<U: ColumnIndex>(_: &Statement, _: U) -> Result<Self> {
        Err(Error)
    }
}
