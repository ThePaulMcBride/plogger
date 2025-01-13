use serde::{Deserialize, Serialize};
use time::Date;
use time::Duration;

#[derive(Debug, Serialize, Deserialize)]
pub struct Log {
    pub date: Date,
    pub aircraft_type: String,
    pub aircraft_identifier: String,
    pub departure_airport: String,
    pub arrival_airport: String,
    pub pic_time: Option<Duration>,
    pub picus_time: Option<Duration>,
    pub night_time: Option<Duration>,
    pub cross_country_time: Option<Duration>,
    pub simulated_instrument_time: Option<Duration>,
    pub actual_instrument_time: Option<Duration>,
    pub remarks: Option<String>,
}

#[derive(Default, Clone)]
pub struct Invalid;

// These could be an enum
#[derive(Clone)]
pub struct Solo;
#[derive(Clone)]
pub struct Instructed;
#[derive(Clone)]
pub struct Mixed;
#[derive(Clone)]
pub struct FlightDate(Date);
#[derive(Clone)]
pub struct AircraftType(String);
#[derive(Clone)]
pub struct AircraftIdentifier(String);
#[derive(Clone)]
pub struct DepartureAirport(String);

/// ```compile_fail
///
/// fn it_throws_error_when_building_with_missing_date() {
///     let log_builder = LogBuilder::new();
///     let log = log_builder
///         .aircraft_type(String::from("Skyranger Swift"))
///         .aircraft_identifier(String::from("G-CEZE"))
///         .departure_airport(String::from("KJFK"))
///         .build();
/// }
///
///````
///```compile_fail
/// fn it_throws_error_when_building_with_missing_aircraft_type() {
///     let now = time::OffsetDateTime::now_utc();
///     let log_builder = LogBuilder::new();
///     let log = log_builder
///         .date(now.date())
///         .aircraft_identifier(String::from("G-CEZE"))
///         .departure_airport(String::from("KJFK"))
///         .build();
/// }
///```
///```compile_fail
/// fn it_throws_error_when_building_with_missing_aircraft_identifier() {
///     let now = time::OffsetDateTime::now_utc();
///     let log_builder = LogBuilder::new();
///     let log = log_builder
///         .date(now.date())
///         .aircraft_type(String::from("Skyranger Swift"))
///         .departure_airport(String::from("KJFK"))
///         .build();
/// }
///```
///```compile_fail
/// fn it_throws_error_when_building_with_missing_departure_airport() {
///     let now = time::OffsetDateTime::now_utc();
///     let log_builder = LogBuilder::new();
///     let log = log_builder
///         .date(now.date())
///         .aircraft_identifier(String::from("G-CEZE"))
///         .aircraft_type(String::from("Skyranger Swift"))
///         .build();
/// }
/// ```

#[derive(Default, Clone)]
pub struct LogBuilder<FT, FD, AT, AI, DA> {
    date: FD,
    aircraft_type: AT,
    aircraft_identifier: AI,
    departure_airport: DA,
    arrival_airport: Option<String>,
    pic_time: Option<Duration>,
    picus_time: Option<Duration>,
    night_time: Option<Duration>,
    cross_country_time: Option<Duration>,
    simulated_instrument_time: Option<Duration>,
    actual_instrument_time: Option<Duration>,
    remarks: Option<String>,
    flight_type_marker: std::marker::PhantomData<FT>,
}

impl LogBuilder<Invalid, Invalid, Invalid, Invalid, Invalid> {
    pub fn new() -> Self {
        LogBuilder::default()
    }
}

impl<FT, AT, AI, DA> LogBuilder<FT, Invalid, AT, AI, DA> {
    pub fn date(self, date: Date) -> LogBuilder<FT, FlightDate, AT, AI, DA> {
        LogBuilder {
            date: FlightDate(date),
            aircraft_type: self.aircraft_type,
            aircraft_identifier: self.aircraft_identifier,
            departure_airport: self.departure_airport,
            arrival_airport: self.arrival_airport,
            pic_time: self.pic_time,
            picus_time: self.picus_time,
            night_time: self.night_time,
            cross_country_time: self.cross_country_time,
            simulated_instrument_time: self.simulated_instrument_time,
            actual_instrument_time: self.actual_instrument_time,
            remarks: self.remarks,
            flight_type_marker: std::marker::PhantomData,
        }
    }
}

impl<FT, FD, AI, DA> LogBuilder<FT, FD, Invalid, AI, DA> {
    pub fn aircraft_type(self, aircraft_type: &str) -> LogBuilder<FT, FD, AircraftType, AI, DA> {
        LogBuilder {
            date: self.date,
            aircraft_type: AircraftType(aircraft_type.into()),
            aircraft_identifier: self.aircraft_identifier,
            departure_airport: self.departure_airport,
            arrival_airport: self.arrival_airport,
            pic_time: self.pic_time,
            picus_time: self.picus_time,
            night_time: self.night_time,
            cross_country_time: self.cross_country_time,
            simulated_instrument_time: self.simulated_instrument_time,
            actual_instrument_time: self.actual_instrument_time,
            remarks: self.remarks,
            flight_type_marker: std::marker::PhantomData,
        }
    }
}

impl<FT, FD, AC, DA> LogBuilder<FT, FD, AC, Invalid, DA> {
    pub fn aircraft_identifier(
        self,
        aircraft_identifier: &str,
    ) -> LogBuilder<FT, FD, AC, AircraftIdentifier, DA> {
        LogBuilder {
            date: self.date,
            aircraft_type: self.aircraft_type,
            aircraft_identifier: AircraftIdentifier(aircraft_identifier.into()),
            departure_airport: self.departure_airport,
            arrival_airport: self.arrival_airport,
            pic_time: self.pic_time,
            picus_time: self.picus_time,
            night_time: self.night_time,
            cross_country_time: self.cross_country_time,
            simulated_instrument_time: self.simulated_instrument_time,
            actual_instrument_time: self.actual_instrument_time,
            remarks: self.remarks,
            flight_type_marker: std::marker::PhantomData,
        }
    }
}

impl<FT, FD, AC, AI> LogBuilder<FT, FD, AC, AI, Invalid> {
    pub fn departure_airport(
        self,
        departure_airport: &str,
    ) -> LogBuilder<FT, FD, AC, AI, DepartureAirport> {
        LogBuilder {
            date: self.date,
            aircraft_type: self.aircraft_type,
            aircraft_identifier: self.aircraft_identifier,
            departure_airport: DepartureAirport(departure_airport.into()),
            arrival_airport: self.arrival_airport,
            pic_time: self.pic_time,
            picus_time: self.picus_time,
            night_time: self.night_time,
            cross_country_time: self.cross_country_time,
            simulated_instrument_time: self.simulated_instrument_time,
            actual_instrument_time: self.actual_instrument_time,
            remarks: self.remarks,
            flight_type_marker: std::marker::PhantomData,
        }
    }
}

impl<FT, FD, AC, AI, DA> LogBuilder<FT, FD, AC, AI, DA> {
    pub fn arrival_airport(mut self, arrival_airport: &str) -> Self {
        self.arrival_airport = Some(arrival_airport.into());
        self
    }

    pub fn night_time(mut self, night_time: Duration) -> Self {
        self.night_time = Some(night_time);
        self
    }

    pub fn cross_country_time(mut self, cross_country_time: Duration) -> Self {
        self.cross_country_time = Some(cross_country_time);
        self
    }

    pub fn simulated_instrument_time(mut self, simulated_instrument_time: Duration) -> Self {
        self.simulated_instrument_time = Some(simulated_instrument_time);
        self
    }

    pub fn actual_instrument_time(mut self, actual_instrument_time: Duration) -> Self {
        self.actual_instrument_time = Some(actual_instrument_time);
        self
    }

    pub fn remarks(mut self, remarks: Option<String>) -> Self {
        self.remarks = remarks;
        self
    }
}

impl<FD, AC, AI, DA> LogBuilder<Invalid, FD, AC, AI, DA> {
    pub fn pic_time(self, pic_time: Duration) -> LogBuilder<Solo, FD, AC, AI, DA> {
        LogBuilder {
            date: self.date,
            aircraft_type: self.aircraft_type,
            aircraft_identifier: self.aircraft_identifier,
            departure_airport: self.departure_airport,
            arrival_airport: self.arrival_airport,
            pic_time: Some(pic_time),
            picus_time: None,
            night_time: self.night_time,
            cross_country_time: self.cross_country_time,
            simulated_instrument_time: self.simulated_instrument_time,
            actual_instrument_time: self.actual_instrument_time,
            remarks: self.remarks,
            flight_type_marker: std::marker::PhantomData,
        }
    }

    pub fn picus_time(self, picus_time: Duration) -> LogBuilder<Instructed, FD, AC, AI, DA> {
        LogBuilder {
            date: self.date,
            aircraft_type: self.aircraft_type,
            aircraft_identifier: self.aircraft_identifier,
            departure_airport: self.departure_airport,
            arrival_airport: self.arrival_airport,
            pic_time: None,
            picus_time: Some(picus_time),
            night_time: self.night_time,
            cross_country_time: self.cross_country_time,
            simulated_instrument_time: self.simulated_instrument_time,
            actual_instrument_time: self.actual_instrument_time,
            remarks: self.remarks,
            flight_type_marker: std::marker::PhantomData,
        }
    }
}

impl<FD, AC, AI, DA> LogBuilder<Solo, FD, AC, AI, DA> {
    pub fn picus_time(self, picus_time: Duration) -> LogBuilder<Mixed, FD, AC, AI, DA> {
        LogBuilder {
            date: self.date,
            aircraft_type: self.aircraft_type,
            aircraft_identifier: self.aircraft_identifier,
            departure_airport: self.departure_airport,
            arrival_airport: self.arrival_airport,
            pic_time: self.pic_time,
            picus_time: Some(picus_time),
            night_time: self.night_time,
            cross_country_time: self.cross_country_time,
            simulated_instrument_time: self.simulated_instrument_time,
            actual_instrument_time: self.actual_instrument_time,
            remarks: self.remarks,
            flight_type_marker: std::marker::PhantomData,
        }
    }
}

impl<FD, AC, AI, DA> LogBuilder<Instructed, FD, AC, AI, DA> {
    pub fn pic_time(self, picus_time: Duration) -> LogBuilder<Mixed, FD, AC, AI, DA> {
        LogBuilder {
            date: self.date,
            aircraft_type: self.aircraft_type,
            aircraft_identifier: self.aircraft_identifier,
            departure_airport: self.departure_airport,
            arrival_airport: self.arrival_airport,
            pic_time: Some(picus_time),
            picus_time: self.picus_time,
            night_time: self.night_time,
            cross_country_time: self.cross_country_time,
            simulated_instrument_time: self.simulated_instrument_time,
            actual_instrument_time: self.actual_instrument_time,
            remarks: self.remarks,
            flight_type_marker: std::marker::PhantomData,
        }
    }
}

impl LogBuilder<Solo, FlightDate, AircraftType, AircraftIdentifier, DepartureAirport> {
    pub fn build(self) -> Log {
        let departure_airport = self.departure_airport.0;
        let arrival_airport = self.arrival_airport.unwrap_or(departure_airport.clone());
        Log {
            date: self.date.0,
            aircraft_type: self.aircraft_type.0,
            aircraft_identifier: self.aircraft_identifier.0,
            departure_airport,
            arrival_airport,
            pic_time: self.pic_time,
            picus_time: self.picus_time,
            night_time: self.night_time,
            cross_country_time: self.cross_country_time,
            simulated_instrument_time: self.simulated_instrument_time,
            actual_instrument_time: self.actual_instrument_time,
            remarks: self.remarks,
        }
    }
}

impl LogBuilder<Instructed, FlightDate, AircraftType, AircraftIdentifier, DepartureAirport> {
    pub fn build(self) -> Log {
        let departure_airport = self.departure_airport.0;
        let arrival_airport = self.arrival_airport.unwrap_or(departure_airport.clone());
        Log {
            date: self.date.0,
            aircraft_type: self.aircraft_type.0,
            aircraft_identifier: self.aircraft_identifier.0,
            departure_airport,
            arrival_airport,
            pic_time: self.pic_time,
            picus_time: self.picus_time,
            night_time: self.night_time,
            cross_country_time: self.cross_country_time,
            simulated_instrument_time: self.simulated_instrument_time,
            actual_instrument_time: self.actual_instrument_time,
            remarks: self.remarks,
        }
    }
}

impl LogBuilder<Mixed, FlightDate, AircraftType, AircraftIdentifier, DepartureAirport> {
    pub fn build(self) -> Log {
        let departure_airport = self.departure_airport.0;
        let arrival_airport = self.arrival_airport.unwrap_or(departure_airport.clone());
        Log {
            date: self.date.0,
            aircraft_type: self.aircraft_type.0,
            aircraft_identifier: self.aircraft_identifier.0,
            departure_airport,
            arrival_airport,
            pic_time: self.pic_time,
            picus_time: self.picus_time,
            night_time: self.night_time,
            cross_country_time: self.cross_country_time,
            simulated_instrument_time: self.simulated_instrument_time,
            actual_instrument_time: self.actual_instrument_time,
            remarks: self.remarks,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_current_date() -> Date {
        let now = time::OffsetDateTime::now_utc();
        now.date()
    }

    #[test]
    fn it_builds_with_minimum_args() {
        let today = get_current_date();
        let log_builder = LogBuilder::new();
        let log = log_builder
            .date(today)
            .aircraft_type("Skyranger Swift")
            .aircraft_identifier("G-CEZE")
            .departure_airport("KJFK")
            .pic_time(Duration::hours(1))
            .build();

        assert_eq!(log.departure_airport, "KJFK");
    }

    #[test]
    fn it_sets_arrival_airport() {
        let today = get_current_date();
        let log_builder = LogBuilder::new();
        let log = log_builder
            .date(today)
            .aircraft_type("Skyranger Swift")
            .aircraft_identifier("G-CEZE")
            .departure_airport("KJFK")
            .arrival_airport("EGKK")
            .pic_time(Duration::hours(1))
            .build();

        assert_eq!(log.arrival_airport, "EGKK");
    }

    #[test]
    fn it_defaults_arrival_airport_if_not_provided() {
        let today = get_current_date();
        let log_builder = LogBuilder::new();
        let log = log_builder
            .date(today)
            .aircraft_type("Skyranger Swift")
            .aircraft_identifier("G-CEZE")
            .departure_airport("KJFK")
            .pic_time(Duration::hours(1))
            .build();

        assert_eq!(log.arrival_airport, "KJFK");
    }
}
