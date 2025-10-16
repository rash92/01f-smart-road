Project File Structure
This structure follows the standard conventions for a Rust binary application (cargo new smart-road --bin), where all source code lives inside the src/ directory.

The flat structure at the top level of src/ confirms that all your custom modules are siblings (declared directly in main.rs), which validates why crate:: is the most reliable way to handle imports between them.

```
smart-road/
├── src/
│   ├── constants.rs          <- Global constants (ROAD_WIDTH, LANE_WIDTH)
│   ├── intersection.rs       <- Draws the central box, stop lines, and crosswalks.
│   ├── main.rs               <- Crate root, main loop, input, and module declarations.
│   ├── road.rs               <- Draws road pavement and lane markings (dividers).
│   ├── stats.rs              <- Function to format and display final statistics.
│   ├── vehicle.rs            <- Autonomous Vehicle (AV) entity, physics, and turning logic.
│   └── smart_intersection.rs <- (Future File) Will contain the SIM scheduling algorithm.
└── Cargo.toml                <- Project manifest and dependency list.
```

Module Roles and Responsibilities
This project uses a modular structure to clearly separate the game logic (Autonomous Vehicle physics and scheduling) from the visual components (road drawing). This ensures that the Smart Intersection Management (SIM) algorithm can be developed and tested independently of the graphics.

I. Logic and Data Modules (The Control System)
These modules define the simulation's state, physics, and decision-making logic.

Module

Primary Role

Key Responsibilities

Focus for Development

vehicle.rs

The Autonomous Vehicle Entity

Defines the Vehicle struct, its Route, VelocityTier, and handles all frame-by-frame movement. Contains the core physics formulas for calculating time-to-clear metrics.

Edit only to change how a car moves, turns, or calculates its physics metrics.

constants.rs

Global Configuration

Stores all global, unchanging numeric values used across the crate (e.g., ROAD_WIDTH, INTERSECTION_START, LANE_WIDTH, SAFE_DISTANCE).

Edit only to change the physical dimensions or core setup values.

smart_intersection.rs

Smart Intersection Manager (SIM)

(Core of the project) Implements the collision-avoidance scheduling algorithm. It actively checks for path conflicts between AVs and adjusts their current_velocity (speed control) to ensure safety and flow.

This is where you will write your entire SIM algorithm (Conflict detection and speed assignment).

stats.rs

Reporting

Contains the public function display_statistics used to format and output all final performance data (Max/Min Speed, Clearance Times, Close Calls) upon exiting the simulation.

Edit only to add or change a statistical metric for the final report.

II. Rendering Modules (The Visual World)
These modules define the graphical assets and the layout of the environment.

Module

Primary Role

Key Responsibilities

Focus for Development

road.rs

Road Segments Drawing

Draws the dark grey pavement and all lane markings (dashed white lines, double yellow centerline) in the four segments outside the central intersection box.

Change the appearance of lane stripes or the pavement color.

intersection.rs

Crossing Area Drawing

Draws the central gray intersection square, the crosswalks, and the thick white stop lines that define the boundary of the control zone.

Change the color of the intersection or the visual location of the stop lines/crosswalks.

III. Execution Module (The Engine)
Module

Primary Role

Key Responsibilities

Focus for Development

main.rs

Application Entry Point

Initializes SDL2, sets up the world, handles input (spawning, pause, exit), controls the frame timing using dt, and executes the core update() and draw() sequence each frame.

Edit this to instantiate the SIM manager and call its methods inside the update loop.

## current functionality

- main.rs
  - Initialization: Correctly sets up SDL2, loads the font, initializes the $900 \times 900$ screen and the $300 \text{px}$ road geometry using the constants module.
  - Update Loop: Calculates time delta (dt) correctly. It runs the core physics loop over all vehicles.
  - Stats Collection: Correctly updates max_velocity_achieved, min_velocity_achieved, and collects time_in_system upon vehicle exit.
  - Drawing: Correctly draws the roads, intersection, and vehicles in the right order and includes a functional HUD using SDL2_ttf.
- road.rs
  - Drawing: Flawless. Correctly draws the double yellow centerline and the dashed white lane dividers, skipping the central intersection area.
- vehicle.rs
  - Vehicle Placement: Correctly calculated based on the new $50 \text{px}$ lane geometry.
  - Physics (update): The movement calculation is correctly based on time delta (dt) and current_velocity (pixels = speed $\times$ time).
  - Intersection Entry: The check_intersection_entry logic is correct, flagging the vehicle once it enters the $300-600$ zone.
  - Turning (check_and_apply_turn): The logic is mathematically sound: it checks if the car's center falls within a $10 \times 10$ box around the calculated turn pivot point, snaps the center, and applies the rotation.

## need to add

- smart_intersection.rs

  - Collision Avoidance: There is no code to prevent cars from running into each other in the intersection or stacking up in the same lane. Crashes will happen instantly.

- vehicle.rs

  - calculate_exit_metrics Not Used: This crucial method (calculating time_to_clear and distance_to_clear) is calculated but never called by any management system, rendering the SIM's primary input useless.
  - Incomplete Turning Logic: The logic identifies the turn point but lacks the visual animation requirement. The project requires manipulating the image (i.e., rotating the car graphically) as it turns, not just snapping its dimensions.

  ## function need to change

- main.rs
  - is_safe_to_spawn: Too Permissive.
    Only checks a 400ms time buffer. It does not check for a physical space between the last spawned car and the car currently at the stop line. (This needs the physical check from the earlier discussion). -- > done. move to vehicle.rs can_spawn function
- vehicle.rs
  Change apply_turn to Use a Rotation Queue

  1. Stop Movement: When the car reaches the turn point, freeze its movement.

  2. Queue Rotation: Over the next 5-10 frames, gradually change its visual appearance (or, when using sprites, swap the asset from "facing North" to "facing West").

  3. Resume Movement: Once the visual rotation is complete, swap the dimensions and resume movement in the new direction.
