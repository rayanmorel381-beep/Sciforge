#[cfg(feature = "maths")]
#[test]
fn partial_restart_and_iteration_report() {
    use sciforge_lib::maths::sparse::{StopReason, gmres_operator};
    let r = gmres_operator(&[3., 4.], 1e-10, 1, 20, |v| v.to_vec(), |v| v.to_vec()).unwrap();
    assert_eq!(r.status, StopReason::Converged);
    assert_eq!(r.iterations, 1);
    assert!(r.residual_norm < 1e-10);
    let r = gmres_operator(
        &[1., 1.],
        1e-12,
        1,
        20,
        |v| vec![v[0], 2. * v[1]],
        |v| v.to_vec(),
    )
    .unwrap();
    assert_eq!(r.status, StopReason::IterationLimit);
    assert!(r.residual_norm > 0.1);
}
#[cfg(feature = "astronomy")]
#[test]
fn j2000_earth_moon_barycenter() {
    use sciforge_lib::astronomy::ephemeris::*;
    let s = state(Body::EarthMoonBarycenter, 2451545., Frame::EclipticJ2000).unwrap();
    assert!(
        (s.position_au[0] + 0.1772).abs() < 0.0002 && (s.position_au[1] - 0.9672).abs() < 0.0002
    );
    assert!((s.velocity_au_per_day[0] + 0.0172).abs() < 0.0001);
    assert!(state(Body::Mars, 100., Frame::EquatorialJ2000).is_none());
}
#[cfg(feature = "meteorology")]
#[test]
fn dry_and_moist_ascent() {
    use sciforge_lib::meteorology::sounding::*;
    let p = [100000., 95000., 70000.];
    let t = parcel_profile(&p, 300., 290.).unwrap();
    assert_eq!(t[0], 300.);
    assert!((t[1] - 300. * 0.95_f64.powf(287.05 / 1004.)).abs() < 1e-8);
    assert!(t[2] > 300. * 0.7_f64.powf(287.05 / 1004.) && t[2] < t[1]);
    assert_eq!(
        sounding_energy(&p, &[0., 500., 3000.], &t, 290.),
        Some((0., 0.))
    );
}
#[cfg(feature = "geology")]
#[test]
fn remove_gain_and_phase() {
    use sciforge_lib::geology::waveform::*;
    let corrected = remove_response(&[0., 2., 0., -2.], 4., 0., |hz| {
        if hz == 1. { (0., -2.) } else { (1., 0.) }
    })
    .unwrap();
    for (x, y) in corrected.iter().zip([1., 0., -1., 0.]) {
        assert!((x - y).abs() < 1e-12);
    }
}
#[cfg(feature = "chemistry")]
#[test]
fn molecule_ring_branch_and_query() {
    use sciforge_lib::chemistry::molecular::graph::Molecule;
    let m = Molecule::from_smiles("c1ccccc1O").unwrap();
    assert_eq!(m.bonds().len(), 7);
    let q = Molecule::from_smiles("cO").unwrap();
    assert_eq!(m.find_substructure(&q), Some(vec![5, 6]));
    assert!(Molecule::from_smiles("CC(=O)O").is_ok());
    assert!(Molecule::from_smiles("C1CC").is_err());
}
#[cfg(feature = "biology")]
#[test]
fn tree_exchange() {
    use sciforge_lib::biology::phylogenetics::newick::Node;
    let s = "('A B':1,'C''D':2)root;";
    assert_eq!(Node::from_newick(s).unwrap().to_newick().unwrap(), s);
    let tree = Node::upgma(&["A".into(), "B".into()], &[vec![0., 4.], vec![4., 0.]]).unwrap();
    assert_eq!(tree.to_newick().unwrap(), "(A:2,B:2);");
    assert!(Node::from_newick("(A,B").is_err());
}
#[cfg(feature = "physics")]
#[test]
fn linear_temperature_on_triangles() {
    use sciforge_lib::physics::transport::fem::*;
    let nodes = [[0., 0.], [1., 0.], [1., 1.], [0., 1.], [0.5, 0.5]];
    let elements = [[0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4]];
    let t = steady_heat_2d(
        &nodes,
        &elements,
        2.,
        0.,
        &[(0, 0.), (1, 100.), (2, 100.), (3, 0.)],
    )
    .unwrap();
    assert!((t[4] - 50.).abs() < 1e-9);
}

#[cfg(feature = "geology")]
#[test]
fn instrument_channel_and_units() {
    use sciforge_lib::geology::waveform::*;
    let station = StationResponse {
        channel: "S.BHZ".into(),
        unit: GroundMotionUnit::MetresPerSecond,
        gain: 4.,
        zeros: vec![],
        poles: vec![],
    };
    assert!(station.correct("S.BHN", &[8.], 1., 0.).is_none());
    let trace = station.correct("S.BHZ", &[8.], 1., 0.).unwrap();
    assert_eq!(trace.unit, GroundMotionUnit::MetresPerSecond);
    assert_eq!(trace.samples, [2.]);
}
