# Sources 7: background

Back to the index: [../sources.md](../sources.md).

Practice and measurement sources that are not about this kit. The papers behind the control and
estimation chapters are in the reading list, [../papers/README.md](../papers/README.md), and are
not repeated here.

| ID | Source | Lang | What it is | What we took from it or checked against it | Trust | Licence | Opened |
| --- | --- | --- | --- | --- | --- | --- | --- |
| G1 | Bitcraze, [PWM to thrust](https://www.bitcraze.io/documentation/repository/crazyflie-firmware/master/functional-areas/pwm-to-thrust/) | en | How the Crazyflie's brushed coreless motors were measured (2015 and 2021) | The method for our thrust stand: the drone pushes down on a precision scale and thrust is the weight lost; step the command in sixteen levels and hold each four seconds; log voltage, current and rpm. Findings to expect on our motors too: rpm and voltage against thrust are quadratic, power against thrust is linear, and battery sag under load is large enough that the firmware compensates for it | Primary (measurement report) | Not checked | 2026-12-19, read |
| G2 | Adafruit, [Guide to Excellent Soldering: common problems](https://learn.adafruit.com/adafruit-guide-excellent-soldering/common-problems) | en | Photographs of each joint defect with its repair | The vocabulary and repairs for a soldering manual: disturbed joint, cold joint, insufficient wetting of pad or pin, solder starved, too much solder, bridge, lifted pad. For surface-mount parts: heat the pad first. The companion [surface mount page](https://learn.adafruit.com/adafruit-guide-excellent-soldering/surface-mount) was checked for existence only | Secondary (teaching guide) | Not stated on the page | 2026-12-19, read |
| G3 | [Frapais/Sprig-Drone](https://github.com/Frapais/Sprig-Drone) | en | A single-board ESP32-C3 drone that runs Flix (F6, V14) | Existence only: an example of the same firmware family on a purpose-made board instead of a DevKit on a carrier | Secondary | Not read | 2026-12-19, status |
| G4 | [QGroundControl](https://qgroundcontrol.com/) | en | The ground station the stock firmware can talk to over MAVLink (K9, K10, F3) | Named in every upstream guide as the alternative to the web page; Flix's troubleshooting (F4) says its virtual joystick must be enabled and auto-centre throttle disabled. The site was checked for existence only | Primary | Not checked | 2026-12-19, status |

Four sources.
