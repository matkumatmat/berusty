use ::uuid::Uuid as UuidLib;
use serde::{de::Error as _, Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(transparent)]
pub struct UuidV7(UuidLib);

impl UuidV7 {
    pub fn new() -> Self {
        Self(UuidLib::now_v7())
    }

    pub fn as_uuid(&self) -> &UuidLib {
        &self.0
    }

    pub fn into_uuid(self) -> UuidLib {
        self.0
    }
}

impl Default for UuidV7 {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for UuidV7 {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let uuid = UuidLib::deserialize(deserializer)?;
        if uuid.get_version_num() != 7 {
            return Err(D::Error::custom("expected UUID v7"));
        }
        Ok(Self(uuid))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn new_creates_uuid_v7() {
        let id = UuidV7::new();
        assert_eq!(id.as_uuid().get_version_num(), 7);
    }
    #[test]
    fn serde_roundtrip_success() {
        let id = UuidV7::new();
        let json = serde_json::to_string(&id).unwrap();
        let parsed: UuidV7 = serde_json::from_str(&json).unwrap();
        assert_eq!(id, parsed);
    }

    #[test]
    fn deserialize_rejects_non_v7() {
        // UUID v4 contoh
        let json = "\"00000000-0000-4000-8000-000000000000\"";
        let result = serde_json::from_str::<UuidV7>(json);
        assert!(result.is_err());
    }
}