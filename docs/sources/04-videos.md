# Sources 4: videos and build logs

Back to the index: [../sources.md](../sources.md).

How these were opened: the watch page was fetched and its title, uploader, date and length were
read ("meta"). **No video was played**, so "what it shows" is taken from the title, the description
and the page that links to it, and is marked as such. "Reachable without an account" means the
watch page and its metadata load for an anonymous reader; whether playback is throttled or
region-limited for a given network was not tested.

## The upstream designer's videos (Bilibili, uploader 琛光科技)

The vendor's assembly sheet (K3) sends the reader to a tutorial video that is only in the Baidu
pack. These are the upstream designer's public equivalents and are the ones to watch first.

| ID | Video | Lang | Length | What it shows (from title, description and linking page) | Reachable without an account | Trust | Opened |
| --- | --- | --- | --- | --- | --- | --- | --- |
| V1 | ["45元成本手搓无人机，硬件+源码全开源，照着做就能飞！"](https://www.bilibili.com/video/BV12vsX6xEDa/), 2026-10-28 | zh | 22:23 | The E1 Mini build video: linked from K9 and K10 as the assembly tutorial; its description links the OSHWHub project and CF-Drone. About 128 thousand views | Yes (page and metadata) | Anecdotal medium, primary author | 2026-12-19, meta |
| V2 | ["琛光E1 MINI ESP32无人机 手动控制定高"](https://www.bilibili.com/video/BV1GSsd6CEZ2/), 2026-10-29 | zh | 0:35 | A short flight clip: holding height by hand on the throttle. K9 links it next to the web controller instructions, but by its title it is a demonstration, not a how-to | Yes | As V1 | 2026-12-19, meta |
| V3 | ["琛光E1四轴飞行器漂移的分析和处理"](https://www.bilibili.com/video/BV1Jisd6pE64/), 2026-10-29 | zh | 3:51 | Analysis and handling of drift after take-off: the answer K10's FAQ gives to "it drifts" | Yes | As V1 | 2026-12-19, meta |
| V4 | ["挑战最小ESP32无人机，软硬件全开源"](https://www.bilibili.com/video/BV1tNsf63Ec8/), 2026-10-29 | zh | 11:57 | The E1 Nano (the smaller sibling, K16). Not our board; listed so it is not mistaken for V1 | Yes | As V1 | 2026-12-19, meta |

## Sibling board (Bilibili, uploader 微辣火龙果, the malagis project B6)

| ID | Video | Lang | Length | What it shows (from title and description) | Reachable without an account | Trust | Opened |
| --- | --- | --- | --- | --- | --- | --- | --- |
| V5 | ["开源！ESP32迷你小飞机（迷你小四轴）"](https://www.bilibili.com/video/BV14vyqBFEJn/), 2025-10-28 | zh | 11:08 | The original announcement of the sibling board: 30-pin ESP32, MPU6500, four AO3416, four 8520 motors, an 802035 cell; flown from QGroundControl or an SBUS receiver. The same parts as our kit, soldered on camera by the designer. About 70 thousand views | Yes | Anecdotal | 2026-12-19, meta |
| V6 | ["ESP32迷你无人机V1.4版"](https://www.bilibili.com/video/BV1hPAMzYEHb/), 2026-03-22 | zh | 10:11 | Version 1.4 of the sibling board: accepts either MPU6050 or MPU6500 | Yes | Anecdotal | 2026-12-19, meta |
| V7 | ["ESP32迷你无人机_外场试飞"](https://www.bilibili.com/video/BV1U5Q6BdEhG/), 2026-03-25 | zh | about 1:33 (from the series list; the page does not state it for this entry) | Outdoor flight of the sibling board with an SBUS receiver and a full-size transmitter | Yes | Anecdotal | 2026-12-19, meta |

## Flix (YouTube, uploader Oleg Kalachev)

Lengths were read from the watch page's own metadata.

| ID | Video | Lang | Length | What it shows (from title and the Flix page that links it) | Reachable without an account | Trust | Opened |
| --- | --- | --- | --- | --- | --- | --- | --- |
| V8 | ["Flix v1 — minimalistic ESP32-based quadcopter"](https://youtu.be/hT46CZ1CgC4) | en | 1:49 | The reference Flix build flying: what a correctly working drone of this class looks like in the air | Yes | Primary author, anecdotal medium | 2026-12-19, meta |
| V9 | ["Flix: open source ESP32-based quadcopter made from scratch"](https://youtu.be/8GzzIQ3C6DQ) | en | 1:37 | The first version ("version 0") | Yes | As V8 | 2026-12-19, meta |
| V10 | ["Correct attitude estimation on Flix"](https://youtu.be/yVRN23-GISU) | en | 0:15 | The check Flix's troubleshooting page (F4) asks for: how the attitude display must follow the drone when it is tilted by hand. The model for our own bench check of the IMU axes | Yes | As V8 | 2026-12-19, meta |
| V11 | ["Flix quadcopter in education — RoboCamp"](https://youtu.be/Wd3yaorjTx0) | en | 3:31 | Nine course participants building and flying Flix drones (F6) | Yes | As V8 | 2026-12-19, meta |
| V12 | ["Flix quadcopter position control demo"](https://youtu.be/369Xowm4HcU) | en | 1:32 | Position hold with extra sensors and an overhead camera (RoboCamp 2026): what the bare kit cannot do | Yes | As V8 | 2026-12-19, meta |
| V13 | ["Полет на Flix через ESPNOW-адаптер к пульту Radiomaster TX12"](https://youtu.be/jd94LurAw3Y) | ru | 3:10 | Outdoor flight through an ESP-NOW adapter on a hobby transmitter | Yes | As V8 | 2026-12-19, meta |

## Relatives worth watching for the soldering

| ID | Video | Lang | Length | What it shows (from title and description) | Reachable without an account | Trust | Opened |
| --- | --- | --- | --- | --- | --- | --- | --- |
| V14 | Sprig Labs, ["How I (Eventually) Built a Single-Board ESP32 Drone"](https://youtu.be/82Q-uBq6s48) | en | 15:24 | A build log of a single-board ESP32-C3 drone that runs Flix (listed in F6, files at [Frapais/Sprig-Drone](https://github.com/Frapais/Sprig-Drone)); the title promises the failures on the way | Yes | Anecdotal | 2026-12-19, meta |
| V15 | RG 4 Tech, ["Il drone più piccolo che c'è, da montare da solo"](https://www.youtube.com/watch?v=lbsQTTfEs2I) | it | 31:35 | Per its description: a step-by-step assembly of a different kit (the ESP-FLY design by Max Imagination), from soldering the main board to mounting motors and propellers and flashing. Not our kit; the nearest long-form soldering walk-through found in a Romance language. Nothing was found in Spanish | Yes | Anecdotal | 2026-12-19, meta |

Fifteen sources. Two more video links that sources point to no longer exist; see "Not reachable"
in the index. For generic soldering technique (0603 parts, SOT-23, wick, continuity mode), B9 keeps
a list of Bilibili videos that its author says was collected from search results and not watched;
it was not re-opened here.
