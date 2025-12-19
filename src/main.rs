// Import the necessary Bevy and Space Editor modules
use bevy::prelude::*;
use space_editor::prelude::*;



// Main is the entry point for the app
fn main() {

    // Create a new bevy app
    let mut app = App::default();
        
    // Add the SpinPlugin to the app
    app.add_plugins(SpinPlugin);

    // Finally run the app
    app.run();
}



// Define the SpinPlugin
pub struct SpinPlugin;

// Implement the Plugin trait for SpinPlugin
impl Plugin for SpinPlugin {
    fn build(&self, app: &mut App) {

        // Add main plugins to the app
        app.add_plugins((
            DefaultPlugins,
            SpaceEditorPlugin,
        ));
            
        // Add the startup camera system
        // You can chain App function calls
        app.add_systems(Startup, simple_editor_setup)
            .add_systems(Update, spin_entities);

        // Register the SpinningMarker component and its editor UI 
        app.register_type::<SpinningMarker>()
            .editor_registry::<SpinningMarker>();

        // Register triggers for adding and removing SpinningMarker components
        app.add_observer(on_add_spinning_marker)
            .add_observer(on_remove_spinning_marker);
    }
}



// Define the SpinningMarker component
#[derive(Component, Reflect)]
#[reflect(Component)]
struct SpinningMarker {
    active: bool,
    speed: f32,
    axis: Vec3,
}

// Provide a default implementation for SpinningMarker
impl Default for SpinningMarker {
    fn default() -> Self {
        Self {
            active: false,
            speed: std::f32::consts::PI / 2.0, // 90 degrees per second
            axis: Vec3::Y,
        }
    }
}


// System to spin entities with the SpinningMarker component
fn spin_entities(
    mut spinning_entities: Query<(&SpinningMarker, &mut Transform)>,
    time: Res<Time>,
) {
    // Iteracte over all entities with SpinningMarker and Transform components
    for (marker, mut transform) in spinning_entities.iter_mut() {
        
        // If the spinning is active, rotate the entity
        if marker.active {
            
            // Normalize the axis to avoid scaling issues
            let normalized_axis = if marker.axis.length_squared() == 0.0 {
                Vec3::Y
            } else {
                marker.axis.normalize()
            };

            // Apply rotation based on speed and delta time
            transform.rotate(Quat::from_axis_angle(
                normalized_axis,
                marker.speed * time.delta_secs(),
            ));
        }
    }
}


// Trigger for detecting when SpinningMarker is added
fn on_add_spinning_marker(
    trigger: On<Add, SpinningMarker>,
) {
    println!("SpinningMarker component added to entity: {:?}", trigger.entity);
}

// Trigger for detecting when SpinningMarker is removed
fn on_remove_spinning_marker(
    trigger: On<Remove, SpinningMarker>,
) {
    println!("SpinningMarker component removed from entity: {:?}", trigger.entity);
}
