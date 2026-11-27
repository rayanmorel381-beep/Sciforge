use crate::Result;
use sciforge_hub::api::CsvParser;

pub struct Records<'a> {
    parser: CsvParser<'a>,
    pub header: Vec<String>,
}
impl<'a> Records<'a> {
    pub fn new(bytes: &'a [u8]) -> Result<Self> {
        let mut parser = CsvParser::new(bytes);
        let header = parser.next_record().map_err(|e| format!("CSV header: {e:?}"))?.ok_or("missing header")?;
        Ok(Self { parser, header })
    }
    pub fn next(&mut self) -> Result<Option<Vec<String>>> {
        let row = self.parser.next_record().map_err(|e| format!("CSV record: {e:?}"))?;
        if row.as_ref().is_some_and(|fields| fields.len() != self.header.len()) {
            return Err("inconsistent CSV row width".into());
        }
        Ok(row)
    }
}
