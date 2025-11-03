## Smart Road Halloween (almost)

![ZombieKart](./assets/zombie-kart.gif)

### Objectives

To create a traffic control strategy and its simulation. It will have to be done without traffic lights and with a smart intersection management strategy.

Overused intersections might lead to severe traffic jams on multiple roads, which wastes drivers' time and money and causes unnecessary air pollution. Additionally, according to a study from the National Highway Traffic Safety Administration in the U.S., it is reported that about 96% of the intersection-related crashes had critical reasons to be the driver's fault, such as inadequate surveillance, false assumption of other actions, and turns with an obstructed view.

[Autonomous vehicles](https://en.wikipedia.org/wiki/Self-driving_car) (AVs) are a promising solution to traffic accidents. An optimistic prediction is that AVs will be publicly available in the next decade, and thus traffic issues related to autonomous vehicles are also being extensively investigated.

Current intersection management strategies, such as the traditional traffic lights and other more advanced methods, are designed exclusively for human drivers. With the rapid development of AVs, new traffic strategies must be taken into account.

This project is our traffic strategy algorithm so that AVs can pass an intersection without any collisions and with a minimum of traffic congestion.

### 🧩 SDL2 Setup

### Add to Cargo.toml:

```
[dependencies]
sdl2 = { version = "0.38.0", features = ["ttf", "image"] }
```

### Then install the SDL2 development libraries on your system:

🐧 Linux (Debian/Ubuntu)

```
sudo apt update
sudo apt install libsdl2-dev libsdl2-ttf-dev libsdl2-image-dev
```

🍎 macOS

```
brew install sdl2 sdl2_ttf sdl2_image
```

🪟 Windows

simple approach

1. Install vcpkg (if you haven't already).
2. Install SDL2 libraries:

```
vcpkg install sdl2[core,ttf,image]:x64-windows
```

That's a good start for the README setup! You've covered the Rust dependencies and the core SDL2 dependencies for Linux and macOS.

To make the setup section complete and more robust, you should add the missing dependency for SDL2 Image, which you included in your Cargo.toml features (image). You should also add the commands for installing the SDL2 Image development library for Linux and macOS.

Here is the finished and complete setup section for your README file:

### SDL2 Setup

Add to Cargo.toml:
Ini, TOML

[dependencies]
sdl2 = { version = "0.38.0", features = ["ttf", "image"] }
Then install the SDL2 development libraries on your system:
The sdl2 library requires the corresponding native libraries to be installed on your system to link correctly. Since the ttf and image features are enabled, their native libraries are also required.

🐧 Linux (Debian/Ubuntu)

```Bash
sudo apt update
sudo apt install libsdl2-dev libsdl2-ttf-dev libsdl2-image-dev
```

🍎 macOS

```Bash

brew install sdl2 sdl2_ttf sdl2_image
```

🪟 Windows
The simplest approach is often to use the vcpkg package manager.

Install vcpkg (if you haven't already).

Install SDL2 libraries:

```

vcpkg install sdl2[core,ttf,image]:x64-windows

```

Alternatively, follow [Rust-SDL2 Windows guide](https://github.com/Rust-SDL2/rust-sdl2#windows-setup)
or install via vcpkg.

### 🚀 Quick Start

```
cargo run
```

### Instructions

#### **Intersection**

There are various shapes of intersections. Our focus is on the widely seen cross intersection, where each lane has a different route:

- turning right
- straight ahead
- turning left

![screenshot](./assets/screenshot.png)

The simplicity of this intersection is that each lane has only one outgoing direction, that is, the route of the vehicle in the
intersection area can only be represented by the corresponding lane.

---

#### **Vehicles**

![screenshot](./assets/coffin-zombie.png)

As stated above we will be considering that all vehicles are autonomous (AVs), also known as self-driving cars.
We will have to take into account the following rules:

1. AVs driving on a lane with a **given route** must follow the direction of that route; the AVs can't change lanes or routes.

2. AVs must have at least 3 different velocities. Therefore the **smart intersection system** can control the velocity of the vehicle.\
   This will be the way of controlling the current velocity/time/distance (depending on the algorithm you implement) of the AVs.

3. Each AV must respect a safety distance from other AVs.\
   If a vehicle is driving at a high velocity and encounters another vehicle, it must detect that vehicle and keep a safe distance from it. It should not collide!
   We are free to decide the safety distance, but it must be a strictly positive value.

4. Other vehicles, such as emergency vehicles, are not considered in this project.

5. We must implement physics for the vehicle, such as `velocity = distance / time`. Each vehicle must have a :

- `time`: the time that the AV takes to leave the intersection
- `distance`: the distance that the AV takes to leave the intersection
- `velocity`: the speed of the AV at the current time

---

#### **Animation**

Animation is required for this project. We have to find some assets for the vehicles and roads.

Animation is not just rendering an image into the canvas. By using assets, we get to decide our "world coordinate system" for the rendered image and therefore create our own animation. But this is not enough. Basically, we must animate while moving.

A simple example of movement animation is imagining a vehicle with a route of `r`. This means that the vehicle arrives at the
intersection and turns right. If we render just an image of the vehicle facing down and it arrives to the point of turning, the rendered image
will continue to be facing down and not right, like it should.

Concluding, we must animate the vehicle while moving, manipulating the image so that it appears that the vehicle is turning.

---

#### **Commands**

You will have to implement several commands so that the simulation can be well tested. The commands to be implemented are the following :

1. The creation of vehicles must be done using the keyboard events. It must be able to randomly generate vehicles with different routes. The keys to be used are the following :

- `Arrow Up`, generate vehicles from south to north.
- `Arrow Down`, generate vehicles from north to south.
- `Arrow Right`, generate vehicles from west to east.
- `Arrow Left`, generate vehicles from east to west.

2. It must also be possible to use the key `R` to continually generate random vehicles (using the game loop).

3. The `Esc` key must finish the simulation and generate a window with all statistics (you can see more about the statistics in the below section).

4. When spamming the same key, the vehicles should not be generated all at the same time. In other words, the vehicles should not be created on top of each other.

5. We have also added keys for spawning in specific lanes for testing purposes. These use the keys 1 through to 9, and 0, - and =, totalling 12 keys for the 12 lanes.

---

#### **Statistics**

Our program must be able to generate statistics. These must be displayed in a window, right after the user tries to exit the simulation.

The statistics must include:

- Max number of vehicles that passed the intersection
- Max velocity of all vehicles (Display the fastest speed achieved)
- Min velocity of all vehicles (Display the slowest speed reached)
- Max time that the vehicles took to pass the intersection (for all vehicles, display the one that took more time)
- Min time that the vehicles took to pass the intersection (for all vehicles, display the one that took less time)
  - The time starts to count whenever the vehicle is detected by the **smart intersection algorithm** until the end of the intersection, which is when the vehicle is removed from the canvas.
- Close calls, this is when both vehicles pass each other with a violation of the safe distance.

---

### Example

You can see an example [here](https://youtu.be/_z8WDX_YS9k).

---

This project will help you learn about:

- Rust programming language
- [sdl2](https://docs.rs/sdl2/0.34.3/sdl2/)
- Animation
- Algorithm
- Mathematics
- Events
