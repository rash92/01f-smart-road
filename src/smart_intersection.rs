// TODO: Collision Avoidance,
// TODO: This is the central intelligence deciding global traffic flow.
// TODO: No single car should control the intersection. It needs access to all other vehicles' states simultaneously to schedule passage.

// ideas: Need to limit how quickly you can spawn cars, need to have some gaps for cars in other directions to fit through.

// maybe allow cars to speed up/ slow down so cars always enter intersection on a specific beat.

// more realistic: Cars stop before the intersection until there's a clear path
// made edits to vehicle.rs to add methods that will be useful. Probably want a struct here that contains all vehicles with methods to do various checks. e.g. slow down all vehicles in a lane simultaneously if car in front has to slow down.

// think i want some extra fields in vehicle struct, instead of just direction and how it's turning, want starting direction, ending direction and/or current direction maybe?


// TODO: add id to vehicle, check and apply turn -> split so i can use check turn in calculating trajectory.
// direction is being used as both starting and current direction, separate them out?
