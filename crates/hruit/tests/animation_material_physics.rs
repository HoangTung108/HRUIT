use hruit::engine::*;
use hruit::engine::{SceneManager,Vector3};
#[test]
fn animation_interpolates_loops_and_restores_authoring() {
    let clip=AnimationClip::new(vec![PositionKey{time:0.,value:Vector3::ZERO},PositionKey{time:2.,value:Vector3::Y*2.}]).unwrap();
    assert_eq!(clip.sample(1.,false),Vector3::Y);
    assert_eq!(clip.sample(3.,true),Vector3::Y);
    assert!(AnimationClip::new(vec![PositionKey{time:0.,value:Vector3::ZERO},PositionKey{time:0.,value:Vector3::Y}]).is_err());
    let mut scenes=SceneManager::default();let s=scenes.create("Animation");let scene=scenes.get_mut(s).unwrap();
    let id=scene.spawn("Animated");
    scene.get_mut(id).unwrap().add_component(AnimatorComponent::new(clip));
    let mut session=AnimationSession::from_scene(scene);
    session.step(scene,1.).unwrap();
    assert_eq!(scene.get(id).unwrap().position(),Vector3::Y);
    scene.set_active(id,false);session.step(scene,1.).unwrap();
    assert_eq!(scene.get(id).unwrap().position(),Vector3::Y);
    session.restore(scene);
    assert_eq!(scene.get(id).unwrap().position(),Vector3::ZERO);
    assert_eq!(scene.get(id).unwrap().get_component::<AnimatorComponent>().unwrap().elapsed(),0.);
}
#[test]
fn keyframe_edits_are_transactional_and_materials_survive_export() {
    let mut clip=AnimationClip::new(vec![PositionKey{time:0.,value:Vector3::ZERO},PositionKey{time:1.,value:Vector3::Y}]).unwrap();
    assert!(clip.replace_keys(vec![PositionKey{time:2.,value:Vector3::ZERO}]).is_err());
    assert_eq!(clip.duration(),1.);
    assert_eq!(clip.sample(0.5,false),Vector3::Y*0.5);
    let mut scene=hruit::player::PlayerScene::default();
    scene.objects.push(scene.objects[0]);
    scene.object_materials=vec![PbrMaterialComponent{base_color:[0.8,0.2,0.1,1.],metallic:0.8,roughness:0.2};2];
    let decoded=hruit::player::PlayerScene::decode(&scene.encode().unwrap()).unwrap();
    assert_eq!(decoded.object_materials,scene.object_materials);
    let (instances,materials)=decoded.render_data().unwrap();
    assert_eq!(materials.len(),1);
    assert_eq!(instances[0].material,instances[1].material);
    assert_eq!(materials[0].metallic,0.8);
    let mut legacy=serde_json::to_value(&scene).unwrap();
    legacy.as_object_mut().unwrap().remove("object_materials");
    let legacy=hruit::player::PlayerScene::decode(&serde_json::to_vec(&legacy).unwrap()).unwrap();
    assert!(legacy.render_data().is_ok());
    scene.object_materials.pop(); assert!(scene.validate().is_err());
}
#[test]
fn material_validation_and_gravity_drive_real_runtime() {
    let mut p=PbrMaterialComponent::default();p.roughness=0.;
    assert_eq!(p.to_material().unwrap().roughness,0.045);
    p.metallic=f32::NAN;assert!(p.to_material().is_err());
    let mut scenes=SceneManager::default();let s=scenes.create("Physics");let scene=scenes.get_mut(s).unwrap();
    let id=scene.spawn("Body");scene.get_mut(id).unwrap().add_component(RigidbodyComponent::default());
    let mut sim=Simulation::from_scene(scene,&Default::default()).unwrap();
    sim.set_gravity(Vector3::Y*9.81).unwrap();
    for _ in 0..60 {sim.step(scene,1./60.).unwrap();}
    assert!(scene.get(id).unwrap().position().y>1.);
    assert!(sim.set_gravity(Vector3::new(f32::NAN,0.,0.)).is_err());
}
