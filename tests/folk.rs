//! The meshes of the townspeople: drawn in the hundreds, so few faces and one mesh each,
//! and of the size and the place that what puts them in the town counts on.

use engine::assets::Assets;
use inkstead::World;

#[test]
fn a_figure_is_one_light_mesh_that_stands_on_the_ground() {
    let assets = Assets::of::<World>().expect("the assets load");
    let folk = [
        "man_0", "man_1", "man_2", "man_3", "woman_0", "woman_1", "woman_2", "woman_3", "child_0", "child_1",
        "monk", "farmer_0", "farmer_1", "merchant",
    ];
    for name in folk {
        let mesh = assets.mesh(name).unwrap_or_else(|| panic!("{name} is not one mesh"));
        let ([_, left, low], [_, right, high]) = mesh.bounds();
        let tall = if name.starts_with("child") { 46.0..51.0 } else { 69.0..73.0 };
        assert!(tall.contains(&high), "{name} is {high} high");
        // The shoes are put under it: there is room for them.
        assert!((3.0..=6.0).contains(&low), "{name} begins at {low}");
        assert!((left + right).abs() < 0.5, "{name} is not in the middle");
        assert!(mesh.triangles().len() <= 190, "{name} has {}", mesh.triangles().len());
    }
    for name in ["cow", "sheep", "pig", "dog", "goose", "hen", "swan", "horse", "rowboat"] {
        let mesh = assets.mesh(name).unwrap_or_else(|| panic!("{name} is not one mesh"));
        assert!(mesh.triangles().len() <= 300, "{name} has {}", mesh.triangles().len());
        // What is on the water goes a little under it.
        let (low, water) = (mesh.bounds().0[2], ["swan", "rowboat"].contains(&name));
        assert!(if water { (-4.0..0.0).contains(&low) } else { low.abs() < 1.0 }, "{name} begins at {low}");
    }
    // What is put together to go along the road.
    for name in ["horse_body", "horse_leg", "cart", "cart_wheel"] {
        assert!(assets.mesh(name).is_some_and(|mesh| mesh.triangles().len() <= 300), "{name}");
    }
}
