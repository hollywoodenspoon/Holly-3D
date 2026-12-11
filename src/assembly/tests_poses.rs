//! Pose States: capture / apply round-trips on the built-in spider mech.

use crate::mech::spider::spawn_railgun;
use crate::scene::{ObjId, Scene};
use bevy::math::Vec3;

fn set(s: &mut Scene, id: ObjId, v: f32) {
    let i = s.assembly.joint_of(id).unwrap();
    s.assembly.joints[i].kind.set_value(v);
    for _ in 0..4 {
        s.solve_assembly();
    }
}

#[test]
fn spider_flags_its_turret_and_gun() {
    let mut s = Scene::default();
    let rig = spawn_railgun(&mut s, Vec3::ZERO);
    assert_eq!(s.assembly.turret, Some(rig.turret));
    assert_eq!(s.assembly.gun, Some(rig.gun));
    assert_eq!(s.jointed_parts().len(), rig.parts().len());
    assert_eq!(s.joint_root(rig.gun), rig.hull);
}

#[test]
fn loading_a_state_restores_the_pose() {
    let mut s = Scene::default();
    let rig = spawn_railgun(&mut s, Vec3::ZERO);
    set(&mut s, rig.turret, 40.0);
    set(&mut s, rig.gun, 20.0);
    let name = s.next_pose_name();
    assert_eq!(name, "State 1");
    let saved = s.capture_pose(&name);
    let gun_at = s.objects[rig.gun].transform;
    set(&mut s, rig.turret, -70.0);
    set(&mut s, rig.gun, 60.0);
    assert!(s.objects[rig.gun].transform.translation.distance(gun_at.translation) > 0.1);
    s.apply_pose(&saved);
    assert!((s.joint_value(rig.turret).unwrap() - 40.0).abs() < 1e-3);
    assert!((s.joint_value(rig.gun).unwrap() - 20.0).abs() < 1e-3);
    let now = s.objects[rig.gun].transform;
    assert!(now.translation.distance(gun_at.translation) < 1e-3);
    assert!(now.rotation.angle_between(gun_at.rotation) < 1e-3);
    s.assembly.poses.push(saved);
    assert_eq!(s.next_pose_name(), "State 2");
}
