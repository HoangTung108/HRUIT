# Hruit Engine API Reference

## Cách import thống nhất

`use hruit::engine::*;` — import runtime, Three và GUI facade.
`use hruit::engine::three::*;` — import nhóm đồ họa Three rõ ràng.
`use hruit::engine::gui::*;` — import nhóm GUI rõ ràng.
`use hruit::engine::templates::*;` — import template script.

## Engine runtime

`Application` — trait vòng đời ứng dụng.
`Application::start(&mut self, engine: &mut Engine)` — gọi một lần khi bắt đầu.
`Application::update(&mut self, engine: &mut Engine)` — gọi mỗi frame.
`Application::fixed_update(&mut self, engine: &mut Engine)` — gọi theo fixed timestep.
`Application::late_update(&mut self, engine: &mut Engine)` — gọi sau update và physics.
`Engine::new() -> Engine` — tạo engine mặc định.
`Engine::step(&mut self, app, real_delta)` — chạy một frame.
`Engine::run(&mut self, app, frames)` — chạy số frame giới hạn.
`Engine::run_forever(&mut self, app)` — chạy đến khi có yêu cầu thoát.
`Engine::request_exit()` — yêu cầu dừng vòng lặp.
`Engine::exit_requested() -> bool` — kiểm tra yêu cầu dừng.
`Engine::scenes` — `SceneManager` quản lý scene.
`Engine::time` — trạng thái thời gian runtime.
`Engine::resources` — kho resource typed `Send + Sync`.
`Engine::jobs` — worker pool đa luồng.
`Engine::callbacks` — callback queue chạy trên main thread.

## Time

`Time::delta` — thời gian frame hiện tại.
`Time::fixed_delta` — khoảng fixed update.
`Time::elapsed` — tổng thời gian chạy.
`Time::frame` — số frame.
`Time::time_scale` — hệ số tốc độ thời gian.
`Time::advance(real_delta)` — cập nhật thời gian.

## SceneManager

`SceneManager::create(name) -> SceneId` — tạo scene và đặt active nếu chưa có scene.
`SceneManager::set_active(id) -> bool` — đổi scene active.
`SceneManager::active() -> Option<&Scene>` — lấy scene active bất biến.
`SceneManager::active_mut() -> Option<&mut Scene>` — lấy scene active có thể sửa.
`SceneManager::get(id) -> Option<&Scene>` — truy vấn scene theo ID.
`SceneManager::get_mut(id) -> Option<&mut Scene>` — truy vấn scene có thể sửa.
`SceneManager::len() -> usize` — số scene.

## Scene

`Scene::spawn(name) -> ObjectId` — tạo GameObject.
`Scene::get(id) -> Option<&GameObject>` — lấy object bất biến.
`Scene::get_mut(id) -> Option<&mut GameObject>` — lấy object có thể sửa.
`Scene::destroy(id) -> bool` — xóa object.
`Scene::set_parent(child, parent) -> bool` — đặt parent và chống vòng lặp hierarchy.
`Scene::children(parent) -> Iterator` — duyệt object con.
`Scene::objects() -> Iterator` — duyệt toàn bộ object.
`Scene::find_by_name(name)` — tìm object đầu tiên theo tên.
`Scene::find_by_tag(tag)` — duyệt object theo tag.
`Scene::roots()` — duyệt object gốc không có parent.
`Scene::world_matrix(id)` — lấy ma trận world đầy đủ.
`Scene::world_transform(id)` — lấy transform world.

## GameObject và OOP

`Object` — trait identity/name dùng cho object.
`GameObject::id() -> ObjectId` — lấy ID.
`GameObject::name() -> &str` — lấy tên.
`GameObject::set_name(name)` — đổi tên.
`GameObject::active() -> bool` — kiểm tra active.
`GameObject::set_active(value)` — bật/tắt object.
`GameObject::tag() -> &str` — lấy tag object.
`GameObject::set_tag(tag)` — gán tag object.
`GameObject::compare_tag(tag) -> bool` — so sánh tag.
`GameObject::parent() -> Option<ObjectId>` — lấy parent.
`GameObject::transform() -> Transform` — lấy local transform.
`GameObject::set_position(position)` — đặt vị trí.
`GameObject::translate(delta)` — dịch chuyển tương đối.
`GameObject::set_rotation(rotation)` — đặt quaternion rotation.
`GameObject::rotate(axis, angle_radians)` — xoay tương đối theo trục.
`GameObject::reset_transform()` — trả transform về mặc định.
`GameObject::set_scale(scale)` — đặt scale hợp lệ.
`GameObject::try_set_scale(scale) -> bool` — từ chối scale âm, zero, NaN.
`GameObject::add_component(component) -> &mut T` — gắn component.
`GameObject::get_component::<T>() -> Option<&T>` — lấy component.
`GameObject::get_component_mut::<T>() -> Option<&mut T>` — lấy component mutable.
`GameObject::has_component::<T>() -> bool` — kiểm tra component.
`GameObject::remove_component::<T>() -> bool` — xóa component theo type.
`GameObject::component_count() -> usize` — đếm component.
`GameObjectBuilder::new(name)` — bắt đầu fluent builder.
`GameObjectBuilder::active(value)` — đặt trạng thái ban đầu.
`GameObjectBuilder::build(scene)` — tạo object.
`GameObjectBuilder::with_component(scene, component)` — tạo object kèm component.
`Prefab::new(name, component)` — tạo prefab typed.
`Prefab::instantiate(scene)` — tạo object từ prefab.

## Component và Behaviour

`Component` — trait nền cho component có type-erasure an toàn.
`ComponentHooks::on_start(context)` — callback khởi động component.
`ComponentHooks::on_update(context)` — callback cập nhật component.
`ComponentContext::object` — ObjectId đang chạy component.
`ComponentContext::time` — Time của frame.
`Behaviour` — trait hành vi kiểu C# MonoBehaviour bằng composition Rust.
`Behaviour::awake(context)` — khởi tạo sớm.
`Behaviour::start(context)` — khởi tạo một lần.
`Behaviour::update(context)` — chạy mỗi frame.
`Behaviour::fixed_update(context)` — vòng fixed physics.
`Behaviour::late_update(context)` — chạy cuối frame.
`BehaviourComponent::new(behaviour)` — bọc Behaviour thành Component.
`BehaviourComponent::enabled()` — kiểm tra behaviour có được chạy không.
`BehaviourComponent::set_enabled(value)` — bật/tắt cập nhật behaviour.
`Script` — trait script mở rộng tương tự Behaviour.
`ScriptComponent::new(script)` — bọc Script thành Component.
`ScriptContext::object` — object của script.
`ScriptContext::time` — thời gian frame.

## Script template

`templates::DEFAULT_BEHAVIOUR` — source script Rust mẫu.
`templates::create_script(path, type_name)` — tạo script mới, không ghi đè file tồn tại.

```rust
create_script("scripts/PlayerController.rs", "PlayerController")?;
```

## Components dựng sẵn

`TransformComponent` — local transform và parent.
`CameraComponent` — camera perspective/orthographic.
`CameraComponent::frustum_corners(world, aspect)` — tính 8 góc frustum.
`MeshRendererComponent` — mesh/material/texture/bounds.
`LightComponent` — light directional, point hoặc spot.
`RigidbodyComponent` — body vật lý và khối lượng.
`ColliderComponent` — collider tổng quát.
`BoxColliderComponent` — collider hộp.
`BoxColliderComponent::from_mesh(mesh)` — tạo bounds từ mesh.
`BoxColliderComponent::world_bounds(world)` — lấy bounds world.
`ObjectColliderComponent` — collider theo mesh object.
`ObjectColliderComponent::from_mesh(mesh_id, mesh)` — tạo collider từ mesh.
`AudioSourceComponent` — component nguồn âm thanh.

## Physics

`Simulation::new()` — tạo hệ thống physics.
`Simulation::step(scene, delta)` — chạy một physics step.
`BodyType::Dynamic` — body chịu lực.
`BodyType::Static` — body cố định.
`BodyType::Kinematic` — body điều khiển bằng code.
`Collider::Box` — collider hộp.
`Collider::Object` — collider mesh.
`collision_layer` — bit layer của collider.
`collision_mask` — bit layer được phép va chạm.
`is_trigger` — chỉ phát event, không phản lực.

## Input

`InputState::press(key)` — nhấn phím.
`InputState::release(key)` — nhả phím.
`InputState::is_pressed(key) -> bool` — đang giữ phím.
`InputState::was_pressed(key) -> bool` — vừa nhấn trong frame.
`InputState::end_frame()` — xóa trạng thái just-pressed.
`Key::Escape/Enter/Space/Left/Right/Up/Down` — phím chuẩn.
`Key::Character(char)` — phím ký tự.

## Hruit standard APIs

`Mathf::clamp(value, min, max)` — giới hạn số thực.
`Mathf::clamp01(value)` — giới hạn trong 0..1.
`Mathf::lerp(a, b, t)` — nội suy tuyến tính giới hạn t.
`Mathf::inverse_lerp(a, b, value)` — chuyển value về tỷ lệ 0..1.
`Mathf::repeat(value, length)` — lặp giá trị trong khoảng length.
`Mathf::move_towards(current, target, max_delta)` — tiến về target không vượt delta.
`Mathf::approximately(a, b)` — so sánh số thực có sai số.
`Debug::log(message)` — ghi log thông tin.
`Debug::warn(message)` — ghi cảnh báo.
`Debug::error(message)` — ghi lỗi.
`FrameContext::time` — Time snapshot cho callback frame.

## Multi-thread và callback

`JobSystem::new(worker_count)` — tạo worker pool.
`JobSystem::submit(|| value) -> JobHandle<T>` — chạy job và lấy kết quả.
`JobSystem::dispatch(|| ...)` — chạy job không cần kết quả.
`JobSystem::worker_count()` — số worker.
`JobHandle::try_recv() -> Option<T>` — poll không block.
`JobHandle::wait() -> T` — chờ kết quả.
`CallbackQueue::push(callback)` — enqueue callback main-thread.
`CallbackQueue::drain() -> usize` — chạy và xóa callback đang chờ.
`CallbackQueue::len() -> usize` — số callback chờ.

## Three facade

`engine::three::PerspectiveCamera` — camera phối cảnh.
`engine::three::OrthographicCamera` — camera trực giao.
`engine::three::Mesh` — vertex/index mesh.
`engine::three::Geometry` — dữ liệu hình học.
`engine::three::Material` — màu, metallic, roughness, texture.
`engine::three::Texture` — dữ liệu texture.
`engine::three::Model` — model gồm mesh/material/texture/instance.
`engine::three::load_glb(bytes)` — import embedded GLB.
`engine::three::Scene` — scene data cho Three renderer.
`engine::three::DirectionalLight` — ánh sáng hướng.
`engine::three::PointLight` — ánh sáng điểm.
`engine::three::SpotLight` — ánh sáng spot.

## Graphics và space

`graphics::Transform` — translation/rotation/scale.
`graphics::Vec3` — vector 3D.
`graphics::Quat` — quaternion rotation.
`graphics::Color` — màu RGBA.
`graphics::MaterialId` — ID material.
`graphics::TextureId` — ID texture.
`space::Bounds` — bounds local/world.
`space::Ray` — tia truy vấn không gian.
`space::Transform3d` — transform 3D đầy đủ.
`space::Transform3d::composed(parent, local)` — compose hierarchy transform.

## Build và package

`BuildProfile::Debug` — build debug.
`BuildProfile::Release` — build tối ưu.
`BuildTarget::Bin(name)` — build binary.
`BuildTarget::Example(name)` — build example.
`BuildOptions::profile` — profile build.
`BuildOptions::locked` — dùng Cargo.lock.
`BuildOptions::offline` — không truy cập network.
`BuildOptions::extra_features` — feature bổ sung.
`BuildOptions::jobs` — số job Cargo.
`BuildSystem::new(root)` — tạo build system.
`BuildSystem::build(&options)` — biên dịch và trả BuildReport.
`BuildReport::executable` — đường dẫn executable.
`package_app(options)` — build và đóng gói app.
`ResourceRegistry::insert(path, kind, bytes)` — thêm tài nguyên bounded.
`ResourceRegistry::load_file(root, relative, kind)` — đọc tài nguyên path-safe.
`ResourceRegistry::get(id)` — truy vấn entry.
`ResourceRegistry::len()` — số resource.

## GUI facade

`engine::gui::Action` — nút/action có icon, shortcut, enabled, selected.
`Action::new(id, label)` — tạo action.
`Action::icon(icon)` — thêm icon.
`Action::shortcut(text)` — hiển thị shortcut.
`Action::show(ui)` — vẽ action đầy đủ.
`Action::compact(ui)` — vẽ icon button gọn.
`engine::gui::tab_bar(ui, id, selected, tabs)` — vẽ tab typed.
`engine::gui::GuiTheme::apply(ctx)` — áp theme có cache.
`engine::gui::PropertyGrid::show(ui, id, closure)` — vẽ bảng thuộc tính.
`engine::gui::Notifications::push(kind, message)` — thêm thông báo giới hạn.
`engine::gui::Notifications::show(ctx)` — vẽ thông báo.
`engine::gui::panel_header(ui, title, count)` — header panel.
`engine::gui::search_field(ui, id, value, hint)` — ô tìm kiếm.
`engine::gui::empty_state(ui, title, description)` — trạng thái rỗng.

## Quy tắc mở rộng

`engine` — nơi đặt runtime, resource, physics và behaviour.
`engine::three` — nơi truy cập toàn bộ đồ họa Three.
`engine::gui` — nơi truy cập toàn bộ GUI.
`EditorClient` — chỉ xử lý layout, input UI và tool editor.
`JobSystem` — dùng cho tải/biên dịch nặng, không sửa UI từ worker.
`CallbackQueue` — đưa kết quả worker về main thread.
`Behaviour`/`Script` — mở rộng hành vi object bằng composition.
