//! Parts whose intersection curves pass a line where a surface has a crease within a few
//! tolerances of a point the trace already stops at. They were refused from #37196 on.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use serde_json::{Value, json};

/// The volume and the number of faces of the one body `commands` make, valid.
fn made(commands: &[(&str, Value)]) -> (f64, u64) {
    let mut s = crate::session();
    for (cmd, p) in commands {
        s.execute(cmd, p).unwrap_or_else(|e| panic!("{cmd} {p}: {e}"));
    }
    let m = s.execute("inspect.measure", &json!({})).unwrap();
    let bodies = m["bodies"].as_array().unwrap();
    assert_eq!(bodies.len(), 1);
    let name = bodies[0]["name"].as_str().unwrap().to_owned();
    let check = solidcraft_kernel::validity(&s.world_state().unwrap().body(&name).unwrap().body);
    assert!(check.ok(), "{check:?}");
    (bodies[0]["volume_mm3"].as_f64().unwrap(), bodies[0]["faces"].as_u64().unwrap())
}

/// As 0.70.0 and 0.71.0 build it: `volume` to a part in a million, and the faces.
fn is_made(commands: &[(&str, Value)], volume: f64, faces: u64) {
    let (got, count) = made(commands);
    assert!((got - volume).abs() < 1e-6 * volume, "{got} against {volume}");
    assert_eq!(count, faces);
}

/// The wall's top is a spline with two dips; the round at its foot runs up to them.
#[test]
fn a_foot_round_under_a_wavy_top_is_built() {
    let commands = [
        (
            "solid.box",
            json!({"length": 22.23554697299431, "width": 46.70407842101173, "height": 2, "corner": [-3.5265469729943115, -23.352039210505865, -2], "operation": "new", "body_name": "A"}),
        ),
        ("sketch.create", json!({"plane": "YZ", "name": "T", "offset": -3.5265469729943115})),
        (
            "sketch.spline.fit_point",
            json!({"points": [[-23.352, 10.893], [-17.514, 10.385], [-11.676, 6.347], [-5.838, 9.114], [0.0, 10.865], [5.838, 9.114], [11.676, 6.347], [17.514, 10.385], [23.352, 10.893]]}),
        ),
        ("sketch.line", json!({"points": [[23.352, 10.893], [23.352039210505865, -1], [-23.352039210505865, -1], [-23.352, 10.893]]})),
        ("sketch.finish", json!({})),
        ("solid.extrude", json!({"sketch": "T", "distance": 3.5265469729943115, "operation": "join", "targets": ["A"]})),
        ("solid.fillet", json!({"edges": [[0, 0, 0]], "radius": 6.709, "body": "A"})),
    ];
    solidcraft_kernel::rigor::following_designs(|| is_made(&commands, 4042.836_645_7, 13));
}

/// A loft from a pentagon to two ellipse-like splines, open at the top.
#[test]
fn a_loft_from_a_pentagon_to_ovals_is_shelled() {
    let commands = [
        ("sketch.create", json!({"plane": {"origin": [0, 0, 0.0], "x_dir": [1, 0, 0], "y_dir": [0, 1, 0]}, "name": "S0"})),
        (
            "sketch.line",
            json!({"points": [[1.3003436334474193e-16, 2.123622311923355], [-2.0196848379044856, 0.6562353840181323], [-1.2482338763877945, -1.7180465399798095], [1.1986524283112097, -1.71804653997981], [2.019684837904486, 0.6562353840181316]], "closed": true}),
        ),
        ("sketch.finish", json!({})),
        (
            "sketch.create",
            json!({"plane": {"origin": [-0.13106556703821892, 0, 1.2296647297887997], "x_dir": [1, 0, 0], "y_dir": [0, 1, 0]}, "name": "S1"}),
        ),
        (
            "sketch.spline.fit_point",
            json!({"points": [[1.5368595362787767, 0.0], [1.0867237998339359, 0.9184978985461724], [9.410550559214447e-17, 1.2989521851351842], [-1.0867237998339359, 0.9184978985461725], [-1.5368595362787767, 1.5907576357712635e-16], [-1.086723799833936, -0.9184978985461724], [-2.823165167764334e-16, -1.2989521851351842], [1.0867237998339356, -0.9184978985461727], [1.5368595362787767, 0.0]]}),
        ),
        ("sketch.finish", json!({})),
        (
            "sketch.create",
            json!({"plane": {"origin": [-0.018564911601940737, 0, 2.4593294595775994], "x_dir": [1, 0, 0], "y_dir": [0, 1, 0]}, "name": "S2"}),
        ),
        (
            "sketch.spline.fit_point",
            json!({"points": [[2.7603744813513886, 0.0], [1.951879514377866, 1.2697048710598422], [1.6902418865175067e-16, 1.795633848864011], [-1.9518795143778658, 1.2697048710598424], [-2.7603744813513886, 2.199017245451953e-16], [-1.9518795143778664, -1.2697048710598422], [-5.07072565955252e-16, -1.795633848864011], [1.9518795143778656, -1.2697048710598426], [2.7603744813513886, 0.0]]}),
        ),
        ("sketch.finish", json!({})),
        ("solid.loft", json!({"sections": [{"sketch": "S0"}, {"sketch": "S1"}, {"sketch": "S2"}], "operation": "new", "body_name": "B"})),
        ("solid.shell", json!({"faces": [[0.007435088398059262, 0.02, 2.4593294595775994]], "thickness": 0.2947474379719439})),
    ];
    solidcraft_kernel::rigor::following_designs(|| is_made(&commands, 9.434_289, 13));
}
