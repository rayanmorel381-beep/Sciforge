use crate::components::exhaust::{CatalyticConverter, DieselParticulateFilter, Muffler};

#[derive(Debug, Clone)]
pub struct ExhaustKit {
    pub doc: CatalyticConverter,
    pub dpf: DieselParticulateFilter,
    pub muffler: Muffler,
}

pub fn entry() -> ExhaustKit {
    ExhaustKit {
        doc: CatalyticConverter::diesel_oxidation(),
        dpf: DieselParticulateFilter::active(3.8),
        muffler: Muffler::standard(76.0),
    }
}
