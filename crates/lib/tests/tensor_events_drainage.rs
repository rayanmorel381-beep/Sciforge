#[cfg(feature = "maths")]
mod maths {
    use sciforge_lib::maths::{
        ode::{Crossing, rk45_until_event},
        tensor::Tensor,
    };
    #[test]
    fn tensor_axes() {
        let a = Tensor::from_vec(&[2, 2], vec![1., 2., 3., 4.]);
        let b = Tensor::from_vec(&[2], vec![10., 20.]);
        assert_eq!(
            a.broadcast_with(&b, |x, y| x + y).unwrap().data(),
            &[11., 22., 13., 24.]
        );
        assert_eq!(
            b.broadcast_to(&[2, 2]).unwrap().data(),
            &[10., 20., 10., 20.]
        );
        assert!(b.broadcast_to(&[3]).is_err());
        assert_eq!(a.sum_axis(0).unwrap().data(), &[4., 6.]);
        assert_eq!(a.mean_axis(1).unwrap().data(), &[1.5, 3.5]);
        assert!(a.sum_axis(2).is_err());
        assert!(Tensor::zeros(&[2, 0]).mean_axis(1).unwrap().data()[0].is_nan());
    }
    #[test]
    fn neural_axes() {
        let mut a = Tensor::from_vec(&[2, 2], vec![1000., -1000., 1001., -999.]);
        a.softmax_axis_in_place(0).unwrap();
        let p = 1. / (1. + 1f64.exp());
        assert!((a.data()[0] - p).abs() < 1e-14);
        assert!((a.data()[3] - (1. - p)).abs() < 1e-14);
        let mut invalid = Tensor::from_vec(&[2], vec![0., f64::NAN]);
        assert!(invalid.softmax_axis_in_place(0).is_err());
        assert_eq!(invalid.data()[0], 0.);
        let a = Tensor::from_vec(&[2], vec![f64::MAX, -f64::MAX]);
        assert_eq!(
            a.rms_norm_axis(0, &[2., 3.], 1e-5).unwrap().data(),
            &[2., -3.]
        );
    }
    #[test]
    fn event_inside_step() {
        let run = |dir| {
            rk45_until_event(
                |t, _| vec![2. * t],
                (0., 2.),
                &[0.],
                1e-9,
                1.,
                |_, y| y[0] - 0.25,
                dir,
                1e-10,
            )
            .unwrap()
        };
        let hit = run(Crossing::Rising);
        assert!((hit.event_time.unwrap() - 0.5).abs() < 2e-10);
        assert!((hit.trajectory.y.last().unwrap()[0] - 0.25).abs() < 2e-10);
        assert!(run(Crossing::Falling).event_time.is_none());
        assert!(
            rk45_until_event(
                |_, _| vec![],
                (0., 1.),
                &[0.],
                1e-9,
                0.2,
                |_, _| 1.,
                Crossing::Either,
                1e-8
            )
            .is_err()
        );
    }
}
#[cfg(feature = "geology")]
#[test]
fn grid_flow() {
    use sciforge_lib::geology::drainage::Drainage;
    let d = Drainage::from_elevations(2, 3, &[5., 4., 3., 4., 3., 1.], 2., 1.).unwrap();
    assert_eq!(d.downstream()[5], None);
    assert_eq!(d.drainage_area(5), Some(12.));
    assert_eq!(d.watershed(5).unwrap(), [true; 6]);
    assert_eq!(
        d.watershed(0).unwrap(),
        [true, false, false, false, false, false]
    );
    let flat = Drainage::from_elevations(1, 2, &[1., 1.], 1., 1.).unwrap();
    assert_eq!(flat.downstream(), &[None, None]);
}
