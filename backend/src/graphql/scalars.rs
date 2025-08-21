use serde::{Deserialize, Serialize};
use async_graphql::{InputValueError, ScalarType, Value};
use chrono::{DateTime as ChronoDateTime, FixedOffset, NaiveDate, SecondsFormat, Utc};
use async_graphql::SimpleObject;

// Connection additional fields
#[derive(Debug, Clone, Serialize, Deserialize, SimpleObject)]
#[graphql(rename_fields = "camelCase")]
pub struct ConnectionExtras {
    pub total_count: i32,
}

//Scalars
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DateTime(ChronoDateTime<Utc>);

#[async_graphql::Scalar]
impl ScalarType for DateTime {
    fn parse(value: Value) -> async_graphql::InputValueResult<Self> {
        if let Value::String(value) = &value {
            let date_time = ChronoDateTime::parse_from_rfc3339(value)?;
            // Parse the integer value
            Ok(DateTime(date_time.to_utc()))
        } else {
            // If the type does not match
            Err(InputValueError::expected_type(value))
        }
    }

    fn to_value(&self) -> async_graphql::Value {
        Value::String(self.0.to_utc().to_rfc3339_opts(SecondsFormat::Millis, true))
    }
}

impl From<DateTime> for ChronoDateTime<Utc> {
    fn from(date_time: DateTime) -> Self {
        date_time.0
    }
}

impl From<ChronoDateTime<Utc>> for DateTime {
    fn from(date_time: ChronoDateTime<Utc>) -> Self {
        DateTime(date_time)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DateTimeISO(ChronoDateTime<FixedOffset>);

#[async_graphql::Scalar]
impl ScalarType for DateTimeISO {
    fn parse(value: Value) -> async_graphql::InputValueResult<Self> {
        if let Value::String(value) = &value {
            let date_time = ChronoDateTime::parse_from_rfc3339(value)?;
            Ok(DateTimeISO(date_time))
        } else {
            // If the type does not match
            Err(InputValueError::expected_type(value))
        }
    }

    fn to_value(&self) -> async_graphql::Value {
        Value::String(self.0.to_rfc3339_opts(SecondsFormat::Millis, true))
    }
}

impl From<DateTimeISO> for ChronoDateTime<Utc> {
    fn from(date_time: DateTimeISO) -> Self {
        date_time.0.to_utc()
    }
}

impl From<ChronoDateTime<Utc>> for DateTimeISO {
    fn from(date_time: ChronoDateTime<Utc>) -> Self {
        DateTimeISO(date_time.with_timezone(&FixedOffset::east_opt(0).unwrap()))
    }
}

impl From<DateTimeISO> for ChronoDateTime<FixedOffset> {
    fn from(date_time: DateTimeISO) -> Self {
        date_time.0
    }
}

impl From<ChronoDateTime<FixedOffset>> for DateTimeISO {
    fn from(date_time: ChronoDateTime<FixedOffset>) -> Self {
        DateTimeISO(date_time)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Date(NaiveDate);

#[async_graphql::Scalar]
impl ScalarType for Date {
    fn parse(value: Value) -> async_graphql::InputValueResult<Self> {
        if let Value::String(value) = &value {
            let date = NaiveDate::parse_from_str(value, "%Y-%m-%d")?;
            Ok(Date(date))
        } else {
            Err(InputValueError::expected_type(value))
        }
    }

    fn to_value(&self) -> async_graphql::Value {
        Value::String(self.0.format("%Y-%m-%d").to_string())
    }
}

impl From<Date> for NaiveDate {
    fn from(date: Date) -> Self {
        date.0
    }
}

impl From<NaiveDate> for Date {
    fn from(date: NaiveDate) -> Self {
        Date(date)
    }
}

// Time scalar for GraphQL
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Time(chrono::NaiveTime);

#[async_graphql::Scalar]
impl ScalarType for Time {
    fn parse(value: Value) -> async_graphql::InputValueResult<Self> {
        if let Value::String(value) = &value {
            let formats = [
                "%H:%M:%S%.f", // HH:MM:SS or HH:MM:SS.sss
                "%H:%M:%S",    // HH:MM:SS
                "%H:%M",       // HH:MM
            ];
            for format in formats {
                match chrono::NaiveTime::parse_from_str(value, format) {
                    Ok(time) => {
                        return Ok(Time(time));
                    }
                    Err(_) => continue,
                }
            }
            Err(InputValueError::custom("Invalid time format"))
        } else {
            Err(InputValueError::expected_type(value))
        }
    }

    fn to_value(&self) -> async_graphql::Value {
        Value::String(self.0.format("%H:%M:%S").to_string())
    }
}

impl From<Time> for chrono::NaiveTime {
    fn from(time: Time) -> Self {
        time.0
    }
}

impl From<chrono::NaiveTime> for Time {
    fn from(time: chrono::NaiveTime) -> Self {
        Time(time)
    }
} 
