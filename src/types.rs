use crate::error::EnigmaTransportError;

pub type TransportResult<T> = Result<T, EnigmaTransportError>;
