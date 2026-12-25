//! Typed column readers for `rusqlite` rows that keep error mapping consistent.

use std::str::FromStr;

use rusqlite::Row;
use veyra_core::error::VeyraError;
use veyra_core::time::Timestamp;

use crate::error::{invalid_stored_row, map_sqlite};

pub(crate) fn string(row: &Row<'_>, index: usize) -> Result<String, VeyraError> {
    row.get(index)
        .map_err(|error| map_sqlite(&error, "read row"))
}

pub(crate) fn optional_string(row: &Row<'_>, index: usize) -> Result<Option<String>, VeyraError> {
    row.get(index)
        .map_err(|error| map_sqlite(&error, "read row"))
}

pub(crate) fn i64_value(row: &Row<'_>, index: usize) -> Result<i64, VeyraError> {
    row.get(index)
        .map_err(|error| map_sqlite(&error, "read row"))
}

pub(crate) fn optional_i64(row: &Row<'_>, index: usize) -> Result<Option<i64>, VeyraError> {
    row.get(index)
        .map_err(|error| map_sqlite(&error, "read row"))
}

pub(crate) fn optional_f64(row: &Row<'_>, index: usize) -> Result<Option<f64>, VeyraError> {
    row.get(index)
        .map_err(|error| map_sqlite(&error, "read row"))
}

pub(crate) fn timestamp(row: &Row<'_>, index: usize) -> Result<Timestamp, VeyraError> {
    Ok(Timestamp::from_unix_millis(i64_value(row, index)?))
}

pub(crate) fn optional_timestamp(
    row: &Row<'_>,
    index: usize,
) -> Result<Option<Timestamp>, VeyraError> {
    Ok(optional_i64(row, index)?.map(Timestamp::from_unix_millis))
}

pub(crate) fn u64_value(row: &Row<'_>, index: usize) -> Result<u64, VeyraError> {
    let value = i64_value(row, index)?;
    u64::try_from(value).map_err(|_| invalid_stored_row())
}

pub(crate) fn optional_u64(row: &Row<'_>, index: usize) -> Result<Option<u64>, VeyraError> {
    let value = optional_i64(row, index)?;
    value
        .map(|value| u64::try_from(value).map_err(|_| invalid_stored_row()))
        .transpose()
}

pub(crate) fn optional_u32(row: &Row<'_>, index: usize) -> Result<Option<u32>, VeyraError> {
    let value = optional_i64(row, index)?;
    value
        .map(|value| u32::try_from(value).map_err(|_| invalid_stored_row()))
        .transpose()
}

pub(crate) fn id<T>(row: &Row<'_>, index: usize) -> Result<T, VeyraError>
where
    T: FromStr<Err = VeyraError>,
{
    parse_stored(&string(row, index)?)
}

pub(crate) fn optional_id<T>(row: &Row<'_>, index: usize) -> Result<Option<T>, VeyraError>
where
    T: FromStr<Err = VeyraError>,
{
    optional_string(row, index)?
        .map(|value| parse_stored(&value))
        .transpose()
}

pub(crate) fn parse_stored<T: FromStr<Err = VeyraError>>(value: &str) -> Result<T, VeyraError> {
    value.parse().map_err(|_| invalid_stored_row())
}

pub(crate) fn bool_from_int(row: &Row<'_>, index: usize) -> Result<bool, VeyraError> {
    Ok(i64_value(row, index)? != 0)
}
