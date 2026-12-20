# Related papers and projects

A reading list for taking this drone further. Every link was opened when the entry was added
(2026-12-19), and titles and authors were checked against the publisher's or arXiv's own record.
**Read first** marks the four to start with. Where each fact about the kit itself came from is a
different document: [../sources.md](../sources.md).

## How does a quadrotor move, and how is it controlled?

| | Paper | What to take from it for this drone |
| --- | --- | --- |
| **Read first** | R. Mahony, V. Kumar, P. Corke. *Multirotor Aerial Vehicles: Modeling, Estimation, and Control of Quadrotor.* IEEE Robotics and Automation Magazine, 2012. [doi:10.1109/MRA.2012.2206474](https://doi.org/10.1109/MRA.2012.2206474) | The tutorial: the rigid-body model, the X mixer and the cascaded attitude loop that `docs/derivations/` builds for this airframe, plus the rotor aerodynamics this repository leaves out. |
| | D. Brescianini, M. Hehn, R. D'Andrea. *Nonlinear Quadrocopter Attitude Control: Technical Report.* ETH Zurich, 2013. [doi:10.3929/ethz-a-009970340](https://doi.org/10.3929/ethz-a-009970340) | An attitude controller on quaternions that gives up yaw before tilt: the sensible next step on a drone whose yaw has no magnetometer to refer to. |
| | T. Lee, M. Leok, N. H. McClamroch. *Control of Complex Maneuvers for a Quadrotor UAV using Geometric Methods on SE(3).* 2010. [arXiv:1003.2005](https://arxiv.org/abs/1003.2005) | Attitude error on the rotation group, with no singularity at 90 degrees; read it before this drone is ever asked to flip. |
| | D. Mellinger, V. Kumar. *Minimum Snap Trajectory Generation and Control for Quadrotors.* ICRA, 2011. [doi:10.1109/ICRA.2011.5980409](https://doi.org/10.1109/ICRA.2011.5980409) | Why a quadrotor can follow any smooth path in position and yaw, and the position controller that would sit above the attitude loop once the board has a height or flow sensor on its spare headers. |

## How does it know which way is up, with one MPU-6500 and nothing else?

| | Paper | What to take from it for this drone |
| --- | --- | --- |
| **Read first** | R. Mahony, T. Hamel, J.-M. Pflimlin. *Nonlinear Complementary Filters on the Special Orthogonal Group.* IEEE Transactions on Automatic Control, 2008. [doi:10.1109/TAC.2008.923738](https://doi.org/10.1109/TAC.2008.923738) | The filter behind `mahony_kp` and `mahony_ki` in `hardware/params.toml`, with the proof that it converges and the gyroscope-bias estimate; it also shows why yaw drifts when only gravity is observed. |
| | D. Tedaldi, A. Pretto, E. Menegatti. *A Robust and Easy to Implement Method for IMU Calibration without External Equipments.* ICRA, 2014. [doi:10.1109/ICRA.2014.6907297](https://doi.org/10.1109/ICRA.2014.6907297) | Accelerometer bias and scale from a set of still poses: the principle behind the six-position calibration the stock firmware asks for (`ca`), and how to do better than six faces with the same module. |
| | M. Faessler, A. Franchi, D. Scaramuzza. *Differential Flatness of Quadrotor Dynamics Subject to Rotor Drag for Accurate Tracking of High-Speed Trajectories.* IEEE Robotics and Automation Letters, 2018. [arXiv:1712.02402](https://arxiv.org/abs/1712.02402) | Rotor drag as a linear term in body velocity: the effect that lets an accelerometer see tilt in flight at all, and one physical reason a correctly calibrated drone still drifts sideways. |

## What do the numbers of a drone this size look like, and how are they measured?

| | Paper | What to take from it for this drone |
| --- | --- | --- |
| **Read first** | J. Förster. *System Identification of the Crazyflie 2.0 Nano Quadrocopter.* Bachelor thesis, ETH Zurich, 2015. [ETH Research Collection](https://www.research-collection.ethz.ch/handle/20.500.11850/214143) | How to measure thrust, torque, inertia and drag of a small quadcopter with brushed coreless motors: the procedure to copy for every `[measure]` line in `hardware/params.toml`. This drone is about three times heavier, so expect the same shapes with different constants. |
| | W. Giernacki, M. Skwierczynski, W. Witwicki, P. Wronski, P. Kozierski. *Crazyflie 2.0 Quadrotor as a Platform for Research and Education in Robotics and Control Engineering.* MMAR, 2017. [doi:10.1109/MMAR.2017.8046794](https://doi.org/10.1109/MMAR.2017.8046794) | What a brushed micro quadcopter is used for in teaching, and its measured parameters as a sanity check for ours. |

## Where could this lead?

| | Paper | What to take from it for this drone |
| --- | --- | --- |
| | J. Eschmann, D. Albani, G. Loianno. *Learning to Fly in Seconds.* 2023. [arXiv:2311.13081](https://arxiv.org/abs/2311.13081) | A learnt low-level controller trained in simulation and run on a Crazyflie's microcontroller: what could replace the PID cascade here once `sim/` matches the measured hardware. An ESP32 has more than enough compute for it. |
| | J. Chen, C. Yu, Y. Xie, F. Gao, and others. *What Matters in Learning A Zero-Shot Sim-to-Real RL Policy for Quadrotor Control? A Comprehensive Study.* 2024. [arXiv:2412.11764](https://arxiv.org/abs/2412.11764) | Which modelling details decide whether a simulated policy flies; a checklist for the plant model in `sim/` (motor lag, battery sag, sensor delay). |

## Open-source projects and documentation

| | Project | What to read in it |
| --- | --- | --- |
| **Read first** | [okalachev/flix](https://github.com/okalachev/flix): [firmware overview](https://github.com/okalachev/flix/blob/master/docs/firmware.md), [troubleshooting](https://github.com/okalachev/flix/blob/master/docs/troubleshooting.md), and the author's [article on building it](https://habr.com/ru/articles/814127/) (Russian) | The project this kit's stock firmware descends from, kept deliberately short: the best single codebase to read next to ours, and a troubleshooting list written from many real builds. It has no licence file: read it, do not copy it. |
| | [Cherglow E1 Mini documentation](http://docs.cherglowtech.com/e-series/e1-mini) and [songge8/CF-Drone](https://github.com/songge8/CF-Drone) (Chinese) | The designer of this board: the build manual, a fault-finding FAQ, and a [parameter table](http://docs.cherglowtech.com/e-series/cf-drone/parameters) with the stock gains to compare ours against. Restrictive licence: read it, do not copy it. |
| | [Bitcraze: PWM to thrust](https://www.bitcraze.io/documentation/repository/crazyflie-firmware/master/functional-areas/pwm-to-thrust/) | Measured thrust against PWM for brushed coreless motors and the test stand that produced it: the template for our thrust stand, and the case for battery-voltage compensation. |
| | [bitcraze/crazyflie-firmware](https://github.com/bitcraze/crazyflie-firmware) | The reference firmware for brushed micro quadcopters. [`sensfusion6.c`](https://github.com/bitcraze/crazyflie-firmware/blob/master/src/modules/src/sensfusion6.c) is a Mahony filter to compare against; the [controller documentation](https://www.bitcraze.io/documentation/repository/crazyflie-firmware/master/functional-areas/sensor-to-control/controllers/) draws the same cascade. |
| | [espressif/esp-drone](https://github.com/espressif/esp-drone) and its [documentation](https://docs.espressif.com/projects/espressif-esp-drone/en/latest/) | The Crazyflie firmware ported to ESP32 chips, named by this board's designer as inspiration. GPL-3.0: read it, do not copy it. |
| | [Espressif: LED control (LEDC)](https://docs.espressif.com/projects/esp-idf/en/latest/esp32/api-reference/peripherals/ledc.html) and [esptool: boot mode selection](https://docs.espressif.com/projects/esptool/en/latest/esp32/advanced-topics/boot-mode-selection.html) | The two chip facts this board leans on: how PWM frequency trades against resolution, and what the strapping pins (two of which are motor pins here) do at reset. |
| | [PX4 controller diagrams](https://docs.px4.io/main/en/flight_stack/controller_diagrams.html) | The full cascade of a production autopilot, to see what sits above an attitude loop. |
| | [Betaflight documentation](https://betaflight.com/docs/wiki) | Tuning practice from racing drones and the habit of tuning from logs instead of by feel. |
| | [x-io: Open source IMU and AHRS algorithms](https://x-io.co.uk/open-source-imu-and-ahrs-algorithms/) | Madgwick's filter and report: the common alternative to Mahony, for comparison. |
| | [gym-pybullet-drones](https://github.com/utiasDSL/gym-pybullet-drones) | A reinforcement-learning environment for Crazyflie-class drones, for the learnt-controller direction above. |
| | [esp-rs/esp-hal](https://github.com/esp-rs/esp-hal) and [esp-rs/espflash](https://github.com/esp-rs/espflash) | The hardware layer under our firmware and the tool that flashes it. |

## Where this could go next

- **Measure, then model.** Build the thrust stand from the Bitcraze page and Förster's thesis, fill
  in the `[measure]` lines of `hardware/params.toml`, and rerun the simulator against a recorded
  step response.
- **Compensate for the battery.** One cell sags by several tenths of a volt under four brushed
  motors; scaling duty by measured voltage is the cheapest improvement in flight feel.
- **Give up yaw before tilt.** Replace the per-axis attitude loop with the reduced-attitude
  controller of Brescianini, Hehn and D'Andrea.
- **Add a sensor, then a loop.** The board has spare headers; a time-of-flight or flow sensor makes
  height and position observable, which is when Mellinger and Kumar's outer loop becomes usable.
- **Learn the inner loop.** With a simulator that matches the hardware, train the rate controller
  as in "Learning to Fly in Seconds" and compare it against the PID on the tether rig.
