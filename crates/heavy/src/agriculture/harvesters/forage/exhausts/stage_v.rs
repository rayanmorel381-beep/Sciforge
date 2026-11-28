use crate::components::exhaust::{CatalyticConverter, DieselParticulateFilter, Muffler};

#[derive(Debug, Clone)]
pub struct ExhaustKit {
    pub doc: CatalyticConverter,
    pub scr: CatalyticConverter,
    pub dpf: DieselParticulateFilter,
    pub muffler: Muffler,
}

pub fn entry() -> ExhaustKit {
    ExhaustKit {
        doc: CatalyticConverter::diesel_oxidation(),
        scr: CatalyticConverter::scr(),
        dpf: DieselParticulateFilter::active(4.5),
        muffler: Muffler::standard(76.0),
    }
}
