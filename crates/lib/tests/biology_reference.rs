#![cfg(feature = "biology")]

use sciforge_lib::biology::*;
use std::f64::consts::LN_2;

fn assert_close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= 1e-11 * expected.abs().max(1.),
        "expected {expected}, got {actual}"
    );
}

#[test]
fn aging_telomere_shortening() {
    assert_close(aging::damage::telomere_shortening(10., 2., 6.), 0.);
}

#[test]
fn bioelectricity_electrotonic_length() {
    assert_close(
        bioelectricity::action_potential::electrotonic_length(6., 4.),
        1.5,
    );
}

#[test]
fn bioenergetics_adenylate_energy_charge() {
    assert_close(
        bioenergetics::atp::adenylate_energy_charge(1., 2., 5.),
        0.25,
    );
}

#[test]
fn biogeography_regional_endemism_index() {
    assert_close(biogeography::climate::regional_endemism_index(3, 8), 0.375);
}

#[test]
fn biomechanics_mean_arterial_pressure() {
    assert_close(biomechanics::fluids::mean_arterial_pressure(120., 75.), 90.);
}

#[test]
fn biophysics_lennard_jones() {
    assert_close(
        biophysics::molecular_dynamics::lennard_jones(2_f64.powf(1. / 6.), 3., 1.),
        -3.,
    );
}

#[test]
fn biostatistics_sensitivity() {
    assert_close(biostatistics::clinical::sensitivity(3, 1), 0.75);
}

#[test]
fn cancer_biology_vessel_density() {
    assert_close(
        cancer_biology::microenvironment::vessel_density(2., 12., 0.25, 2.),
        10.,
    );
}

#[test]
fn cell_chemotaxis_velocity() {
    assert_close(cell::adhesion::chemotaxis_velocity(3., 3., 8.), 4.);
}

#[test]
fn chronobiology_circadian_amplitude_damping() {
    assert_close(
        chronobiology::entrainment::circadian_amplitude_damping(8., LN_2, 2.),
        2.,
    );
}

#[test]
fn cryobiology_freeze_thaw_survival() {
    assert_close(
        cryobiology::freezing::freeze_thaw_survival(1., 0.5, 0.25, 0.5),
        0.1875,
    );
}

#[test]
fn developmental_somitogenesis_clock() {
    assert_close(
        developmental::differentiation::somitogenesis_clock(1., 2., 5., 1.),
        2.,
    );
}

#[test]
fn ecology_shannon_diversity() {
    assert_close(ecology::diversity::shannon_diversity(&[0., 3., 3.]), LN_2);
}

#[test]
fn endocrinology_cortisol_awakening_response() {
    assert_close(
        endocrinology::axes::cortisol_awakening_response(8., 4., -1.),
        8.,
    );
}

#[test]
fn enzyme_ic50_to_ki() {
    assert_close(enzyme::inhibition::ic50_to_ki(12., 6., 2.), 3.);
}

#[test]
fn epigenetics_tad_insulation_score() {
    assert_close(epigenetics::chromatin::tad_insulation_score(9., 3.), 0.75);
}

#[test]
fn ethology_dilution_effect() {
    assert_close(ethology::behavior::dilution_effect(4.), 0.25);
}

#[test]
fn evolution_phenotypic_plasticity() {
    assert_close(
        evolution::adaptation::phenotypic_plasticity(5., 2., -1.5),
        2.,
    );
}

#[test]
fn genetics_fixation_probability_neutral() {
    assert_close(genetics::drift::fixation_probability_neutral(50.), 0.01);
}

#[test]
fn genomics_n50() {
    assert_close(genomics::annotation::n50(&mut [2., 4., 3.]), 3.);
}

#[test]
fn immunology_cytokine_decay() {
    assert_close(immunology::cytokines::cytokine_decay(8., 3., 6.), 2.);
}

#[test]
fn marine_biology_reef_rugosity() {
    assert_close(marine_biology::coral::reef_rugosity(15., 10.), 1.5);
}

#[test]
fn microbiology_minimum_inhibitory_concentration_ratio() {
    assert_close(
        microbiology::biofilm::minimum_inhibitory_concentration_ratio(6., 3.),
        2.,
    );
}

#[test]
fn mycology_remaining_mass() {
    assert_close(mycology::decomposition::remaining_mass(12., LN_2, 2.), 3.);
}

#[test]
fn nutrition_nitrogen_balance() {
    assert_close(
        nutrition::absorption::nitrogen_balance(62.5, 6., 2., 1.),
        1.,
    );
}

#[test]
fn paleobiology_half_life_to_decay_constant() {
    assert_close(
        paleobiology::dating::half_life_to_decay_constant(2.),
        LN_2 / 2.,
    );
}

#[test]
fn parasitology_parasite_aggregation_index() {
    assert_close(
        parasitology::host_parasite::parasite_aggregation_index(6., 4.),
        1.5,
    );
}

#[test]
fn pharmacology_apparent_volume_of_distribution() {
    assert_close(
        pharmacology::absorption::apparent_volume_of_distribution(20., 2.5),
        8.,
    );
}

#[test]
fn phylogenetics_jukes_cantor_distance() {
    assert_close(
        phylogenetics::alignment::jukes_cantor_distance(0.375),
        0.75 * LN_2,
    );
}

#[test]
fn physiology_map_calculation() {
    assert_close(physiology::cardiac::map_calculation(120., 75.), 90.);
}

#[test]
fn plant_biology_canopy_lai() {
    assert_close(plant_biology::ecology::canopy_lai(25., 10.), 2.5);
}

#[test]
fn proteomics_mass_accuracy_ppm() {
    assert_close(
        proteomics::mass_spec::mass_accuracy_ppm(1000., 999.99),
        -10.,
    );
}

#[test]
fn radiobiology_double_strand_break_yield() {
    assert_close(
        radiobiology::dna_damage::double_strand_break_yield(0., 1.),
        0.,
    );
}

#[test]
fn reproduction_blastocyst_cell_count() {
    assert_close(
        reproduction::embryogenesis::blastocyst_cell_count(2., LN_2, 3.),
        16.,
    );
}

#[test]
fn stem_cell_multipotency_index() {
    assert_close(stem_cell::differentiation::multipotency_index(&[1.]), 0.);
}

#[test]
fn structural_lennard_jones_potential() {
    assert_close(
        structural::docking::lennard_jones_potential(2_f64.powf(1. / 6.), 2., 1.),
        -2.,
    );
}

#[test]
fn synthetic_biology_fano_factor() {
    assert_close(synthetic_biology::stochastic::fano_factor(6., 4.), 1.5);
}

#[test]
fn systems_biology_hysteresis_width() {
    assert_close(
        systems_biology::bistability::hysteresis_width(&[3., 5.], &[1., 2.]),
        4.,
    );
}

#[test]
fn tissue_engineering_residence_time() {
    assert_close(
        tissue_engineering::bioreactor::residence_time(90., 12.),
        7.5,
    );
}

#[test]
fn toxicology_bcf_ratio() {
    assert_close(toxicology::accumulation::bcf_ratio(3., 0.25), 12.);
}

#[test]
fn virology_phylogenetic_diversity() {
    assert_close(
        virology::evolution::phylogenetic_diversity(&[0.25, 1., 0.5]),
        1.75,
    );
}

#[test]
fn assembly_metrics_cross_half_of_an_odd_total() {
    let lengths = [2, 4, 3];
    assert_eq!(bioinformatics::assembly_n50(&lengths), 3);
    assert_eq!(bioinformatics::n_metric(&lengths, 0.5), 3);
    assert_eq!(bioinformatics::l50(&lengths), 2);
    assert_eq!(bioinformatics::ng50(&lengths, 9), 3);
    assert_eq!(bioinformatics::quality::n50(&lengths), 3);
}

#[test]
fn interspike_intervals_use_elapsed_time() {
    assert_eq!(
        neuroscience::interspike_intervals(&[1, 4, 9], 0.5),
        [1.5, 2.5]
    );
    assert!(neuroscience::interspike_intervals(&[1], 0.5).is_empty());
}
