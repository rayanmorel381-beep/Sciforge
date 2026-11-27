use crate::{Result, generate::*};
use sciforge_hub::prelude::{DomainType, Experiment, ParameterValue};
use sciforge_hub::api::document::json;
pub fn generate(b: &mut Batch, reports: &mut dyn std::io::Write) -> Result<()> {
    let a = fixture("matrix.json")?;
    let rhs = fixture("rhs.json")?;
    let system = fixture("system.json")?;
    let n = usize::try_from(system["rows"].as_u64().ok_or("missing system dimension")?)?;
    if n == 0 || a["shape"] != json!([n, n]) || rhs["shape"] != json!([n]) || a["index_base"] != 1 {
        return Err("unexpected sparse system shape or index base".into());
    }
    let mut matrix = vec![std::collections::BTreeMap::new(); n];
    let coordinates = a["coordinates"]
        .as_array()
        .ok_or("missing matrix coordinates")?;
    let coefficients = a["values"]
        .as_array()
        .ok_or("missing matrix coefficients")?;
    if coefficients.len() != coordinates.len() {
        return Err("unpaired matrix coordinates".into());
    }
    for (pair, value) in coordinates.iter().zip(coefficients) {
        let index = |axis: usize| -> Result<usize> {
            let i = pair[axis]
                .as_u64()
                .and_then(|v| v.checked_sub(1))
                .ok_or("invalid one-based index")?;
            let i = usize::try_from(i)?;
            if i >= n {
                return Err("matrix index out of range".into());
            }
            Ok(i)
        };
        let i = index(0usize)?;
        let j = index(1usize)?;
        if matrix[i]
            .insert(j, value.as_f64().ok_or("non-numeric coefficient")?)
            .is_some()
        {
            return Err("duplicate matrix coordinate".into());
        }
    }
    let mut row_ptr = vec![0];
    let mut col_idx = Vec::new();
    let mut values = Vec::new();
    for row in matrix {
        for (column, value) in row {
            col_idx.push(column);
            values.push(value);
        }
        row_ptr.push(values.len());
    }
    let b_values = rhs["values"]
        .as_array()
        .ok_or("missing right-hand side")?
        .iter()
        .map(|value| value.as_f64().ok_or("non-numeric right-hand side"))
        .collect::<std::result::Result<Vec<_>, _>>()?;
    if b_values.len() != n {
        return Err("incomplete right-hand side".into());
    }
    let experiment = Experiment::new(DomainType::Maths, "conjugate_gradient")
        .param(
            "a",
            ParameterValue::Sparse {
                rows: n,
                cols: n,
                row_ptr,
                col_idx,
                values,
            },
        )
        .param("b", ParameterValue::Vector(b_values))
        .param("tol", ParameterValue::Scalar(1e-14))
        .param("max_iter", ParameterValue::Integer(100));
    let output = crate::lineage::Recorded::run(reports,&experiment)?;
    if output.len()!=Some(n) {return Err("incomplete sparse solution".into());}
    let solution = array(&[n], output.field("")?);
    for (f, v) in [
        ("matrix.json", a.clone()),
        ("rhs.json", rhs.clone()),
        ("solution.json", solution),
    ] {
        b.asset("linear_system", f, v)?;
    }
    b.emit(
        "linear_system",
        "Manufactured SciForge positive definite system with known exact solution",
        vec![system],
    )?;
    b.emit(
        "sparse_tensor",
        "Sparse one-based symmetric system operator",
        vec![json!({"tensor":a,"unit":unit("1")})],
    )?;
    b.emit("dense_tensor","Right-hand side of the SciForge manufactured system",vec![json!({"tensor":rhs,"axes":["equation"],"unit":unit("1"),"component_meaning":"right-hand side"})])?;
    b.asset("eigenproblem", "matrix.json", fixture("matrix.json")?)?;
    b.emit("eigenproblem","Real symmetric manufactured operator",vec![json!({"matrix_a":"matrix.json","kind":"standard","symmetry":"real symmetric","normalization":"unit Euclidean norm"})])?;
    let mut nodes = Vec::new();
    let mut values = Vec::new();
    for index in 0..=32 {
        let node = polynomial_field(reports, &[0., 1./32.], f64::from(index))?;
        let x = node["value"].as_f64().ok_or("expected a scalar mesh coordinate")?;
        nodes.push(node);
        values.push(polynomial_field(reports, &[0., 0., 1.], x)?);
    }
    let mut edges = Vec::new();
    for (i, pair) in nodes.windows(2).enumerate() {
        let position = |node: &sciforge_hub::api::document::Value| -> Result<ParameterValue> {
            let x = node["value"].as_f64().ok_or("missing mesh coordinate")?;
            Ok(ParameterValue::Vector(vec![x, 0., 0.]))
        };
        let distance = Experiment::new(DomainType::Maths, "vec_distance")
            .param("a", position(&pair[0])?)
            .param("b", position(&pair[1])?);
        let weight = crate::lineage::Recorded::run(reports, &distance)?.field("")?;
        edges.push(json!({"source":i.to_string(),"target":(i+1).to_string(),"weight":weight}));
    }
    for (profile, file, v) in [
        ("interpolation_problem", "nodes.json", json!(nodes)),
        ("interpolation_problem", "values.json", json!(values)),
        (
            "quadrature_problem",
            "integrand.json",
            json!({"expression":"x^2","variable":"x"}),
        ),
        (
            "optimization_problem",
            "bounds.json",
            json!({"x":[-2,2],"y":[-1,3]}),
        ),
        ("optimization_problem", "constraints.json", json!([])),
        (
            "manifold_coordinates",
            "metric.json",
            json!({"components":[["1","0"],["0","r^2"]],"basis":["dr","dtheta"]}),
        ),
        (
            "pde_boundary_value",
            "mesh.json",
            json!({"nodes":nodes,"cells":(0..32).map(|i|[i,i+1]).collect::<Vec<_>>()}),
        ),
        (
            "pde_boundary_value",
            "boundary.json",
            json!({"kind":"Dirichlet","nodes":[0,32],"values":[0,0]}),
        ),
        (
            "statistical_sample",
            "data.json",
            json!({"x":nodes,"y":values}),
        ),
    ] {
        b.asset(profile, file, v)?;
    }
    b.emit("interpolation_problem","Quadratic sampled on 33 equally spaced nodes",vec![json!({"nodes_resource":"nodes.json","values_resource":"values.json","dimension":1,"axis_units":["1"],"domain":"[0,1]","distinct":true,"ordered":true})])?;
    // Integrate the cardinal polynomials at the three reference nodes.
    let mut weights = Vec::new();
    for coefficients in [[1., -3., 2.], [0., 4., -4.], [0., -1., 2.]] {
        let integral = Experiment::new(DomainType::Maths, "simpson_polynomial")
            .param("poly", ParameterValue::Polynomial(coefficients.to_vec()))
            .param("lower", ParameterValue::Scalar(0.))
            .param("upper", ParameterValue::Scalar(1.))
            .param("intervals", ParameterValue::Integer(2));
        weights.push(crate::lineage::Recorded::run(reports,&integral)?.field("")?);
    }
    b.asset(
        "quadrature_problem",
        "rule.json",
        json!({"nodes":[0.,0.5,1.],"weights":weights}),
    )?;
    b.emit(
        "quadrature_problem",
        "Polynomial integral with exact value 1/3",
        vec![json!({"domain":"[0,1]","measure":"dx","integrand_resource":"integrand.json","weights_resource":"rule.json"})],
    )?;
    b.emit("optimization_problem","Bounded Rosenbrock objective with minimum at (1,1)",vec![json!({"variables":["x","y"],"bounds_resource":"bounds.json","constraints_resource":"constraints.json","objective":"(a-x)^2+b*(y-x^2)^2","parameters":{"a":1,"b":100},"sense":"minimize"})])?;
    b.emit("manifold_coordinates","Euclidean plane in polar coordinates, excluding the origin",vec![json!({"manifold":"punctured Euclidean plane","chart":"polar","domain":"r>0, -pi<theta<pi","metric_resource":"metric.json","index_convention":"covariant (r,theta)","coordinate_units":["m","rad"]})])?;
    b.emit("pde_boundary_value","Poisson problem on the unit interval; exact solution x*(1-x)",vec![json!({"mesh_resource":"mesh.json","equation":"-k*u''=f","coefficients":{"k":1,"f":2},"boundary_conditions_resource":"boundary.json"})])?;
    b.emit("statistical_sample","Deterministic systematic sample of a quadratic response",vec![json!({"observation_unit":"grid node","variables":["x","y"],"groups":[],"missing":{"meaning":"missing"},"sampling_design":"complete uniform grid on [0,1]","data_resource":"data.json"})])?;
    b.emit("weighted_graph","One-dimensional mesh adjacency with edge lengths",vec![json!({"graph":{"directed":false,"nodes":(0..=32).map(|i|i.to_string()).collect::<Vec<_>>(),"edges":edges},"weight_unit":unit("m"),"parallel_edges":false,"self_loops":false})])?;
    let mut trajectories = Vec::new();
    for i in 1..=10 {
        let rate = i as f64 / 10.;
        let experiment = Experiment::new(DomainType::Maths, "rk4_exponential_decay")
            .param("rate", ParameterValue::Scalar(rate))
            .param("initial", ParameterValue::Scalar(1.))
            .param("duration", ParameterValue::Scalar(10.))
            .param("steps", ParameterValue::Integer(320));
        let series = crate::lineage::Recorded::run(reports,&experiment)?.field("")?;
        trajectories.push(json!({"rate_per_s":rate,"trajectory":series}));
    }
    b.asset(
        "ode_initial_value",
        "trajectories.json",
        json!(trajectories),
    )?;
    b.emit("ode_initial_value","Exponential decay over ten seconds",(1..=10).map(|i|json!({"system":"dx/dt=-k*x","states":["x"],"state_units":["1"],"parameters":{"k":f64::from(i)/10.},"initial_time":q(0.,"s"),"initial_state":[1.],"final_time":q(10.,"s")})).collect())?;
    b.emit(
        "discrete_signal",
        "Unit amplitude sinusoids on integer Fourier bins; 256 samples at 256 Hz",
        (1..=64)
            .map(|k| {
                let coordinates = (0..256).map(|n| f64::from(n) / 256.).collect::<Vec<_>>();
                let x = harmonic(reports, &coordinates, f64::from(k), 1., 0., 0.)?;
                Ok(json!({"real":x.field("")?,"axis_step":q(1./256.,"s"),"gaps":[]}))
            })
            .collect::<Result<Vec<_>>>()?,
    )?;
    let mut distributions = Vec::new();
    for index in 1..=19 {
        let p = index as f64 / 20.;
        let mut values = Vec::new();
        for k in 0..=20 {
            values.push(crate::lineage::scalar(
                reports,
                DomainType::Maths,
                "prob_binomial_pmf",
                &[("k", f64::from(k)), ("n", 20.), ("p", p)],
            )?);
        }
        let file = format!("binomial-{index}.json");
        b.asset(
            "probability_distribution",
            &file,
            json!({"k":(0..=20).collect::<Vec<_>>(),"mass":values}),
        )?;
        distributions.push(json!({"dimension":1,"support":"integers 0 through 20","normalization":"probability mass sums to one","family":"binomial","parameters":{"n":20,"p":p},"table_resource":file}));
    }
    b.emit(
        "probability_distribution",
        "Normalized binomial counts for 20 independent trials",
        distributions,
    )
}
