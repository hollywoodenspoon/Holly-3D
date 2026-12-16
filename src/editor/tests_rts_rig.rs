//! Rig RTS Moving Parts: objects, joints, posing and undo.

use crate::editor::Editor;
use crate::generators::WorldKind;
use crate::generators::buildings::BuildingKind;
use crate::scene::BaseObject;
use bevy::math::Vec3;

fn rigged(kind: BuildingKind) -> (Editor, Vec<crate::scene::ObjId>) {
    let mut ed = Editor::default();
    ed.create_world(WorldKind::Building(kind), Vec3::new(3.0, -2.0, 0.0));
    assert!(ed.can_rig_rts());
    let ids = ed.rig_rts_parts().unwrap();
    (ed, ids)
}

#[test]
fn rig_makes_one_jointed_object_per_part() {
    let (ed, ids) = rigged(BuildingKind::RepairBay);
    assert_eq!(ids.len(), 2);
    assert_eq!(ed.scene.objects.len(), 3);
    assert_eq!(ed.scene.assembly.joints.len(), 2);
    for &id in &ids {
        let o = &ed.scene.objects[id];
        assert!(matches!(o.base, BaseObject::EditablePoly(_)));
        assert!(o.name.contains("arm_"), "{}", o.name);
        assert!(ed.scene.assembly.joint_of(id).is_some());
    }
    assert_eq!(ed.scene.assembly.grounded.len(), 1);
    assert!(!ed.can_rig_rts(), "the body is no longer a building");
}

#[test]
fn turning_the_dish_moves_only_the_dish() {
    let (mut ed, ids) = rigged(BuildingKind::RadarCentre);
    let dish = ids[0];
    let body = ed.scene.assembly.joints[0].parent;
    let at = |ed: &Editor, id| ed.scene.objects[id].transform;
    let (d0, b0) = (at(&ed, dish), at(&ed, body));
    ed.scene.select_only(Some(dish));
    ed.edit_joint("Turn", true, |k| k.set_value(90.0));
    let (d1, b1) = (at(&ed, dish), at(&ed, body));
    assert!(d0.rotation.angle_between(d1.rotation) > 1.5, "dish turned");
    assert!((d0.translation - d1.translation).length() < 1e-3, "about its own pivot");
    assert_eq!(b0.translation, b1.translation);
}

#[test]
fn door_slides_within_its_stops_and_undo_restores_the_building() {
    let (mut ed, ids) = rigged(BuildingKind::VehicleFactory);
    let door = ids[0];
    let z0 = ed.scene.objects[door].transform.translation.z;
    ed.scene.select_only(Some(door));
    ed.edit_joint("Open", true, |k| k.set_value(100.0));
    let z1 = ed.scene.objects[door].transform.translation.z;
    assert!(z1 > z0 + 3.0 && z1 < z0 + 5.0, "raised to the top stop: {z0} -> {z1}");
    ed.undo();
    ed.undo();
    assert_eq!(ed.scene.objects.len(), 1);
    assert!(ed.can_rig_rts(), "back to the parametric building");
}
