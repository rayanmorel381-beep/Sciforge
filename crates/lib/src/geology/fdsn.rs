//! FDSN web service selection; the caller supplies its HTTPS transport.
pub struct Selection<'a> {
    pub network: &'a str,
    pub station: &'a str,
    pub location: &'a str,
    pub channel: &'a str,
    pub start: &'a str,
    pub end: &'a str,
}
impl Selection<'_> {
    fn query(&self) -> String {
        fn encode(value: &str) -> String {
            use std::fmt::Write;
            let mut s = String::new();
            for b in value.bytes() {
                if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
                    s.push(char::from(b));
                } else {
                    write!(s, "%{b:02X}").unwrap();
                }
            }
            s
        }
        [
            ("net", self.network),
            ("sta", self.station),
            (
                "loc",
                if self.location.is_empty() {
                    "--"
                } else {
                    self.location
                },
            ),
            ("cha", self.channel),
            ("starttime", self.start),
            ("endtime", self.end),
        ]
        .map(|(k, v)| format!("{k}={}", encode(v)))
        .join("&")
    }
    /// The service URL ends in /fdsnws/dataselect/1/query. The service selects the
    /// miniSEED version it supplies.
    pub fn waveforms<E>(
        &self,
        service: &str,
        get: impl FnOnce(&str) -> Result<Vec<u8>, E>,
    ) -> Result<Vec<u8>, E> {
        get(&format!("{service}?{}&format=miniseed", self.query()))
    }
    /// The service URL ends in /fdsnws/station/1/query.
    pub fn stations<E>(
        &self,
        service: &str,
        get: impl FnOnce(&str) -> Result<String, E>,
    ) -> Result<String, E> {
        get(&format!(
            "{service}?{}&level=response&format=xml",
            self.query()
        ))
    }
}
