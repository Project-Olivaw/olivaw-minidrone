# 5. Back up the DevKit, flash the stock firmware, fly it once

**Never done on the real board.** The commands are the documented ones for `espflash`; the
order is our design. What the stock firmware does is described in
[reverse-engineering/03-stock-firmware.md](reverse-engineering/03-stock-firmware.md).

Why bother with the vendor's firmware when the point is to write our own:

- It is the firmware the designer and other buyers fly on this board. If the drone hovers on
  it, the soldering, the motors, the propellers and the battery are good. Later, when our
  firmware misbehaves, the hardware is not a suspect.
- A flashed DevKit holds its motor pins low. An unflashed one may not
  ([derivations/07-mosfet-stage.md](derivations/07-mosfet-stage.md)).

This page has two parts, done at two different moments:

- **Part A**, before the DevKit is ever plugged into the board (stage 5 of the
  [overview](00-overview.md)): back up, flash.
- **Part B**, after the bench checks and with propellers on (stage 9): calibrate and hover.

## Which stock image

There are two ([details](reverse-engineering/03-stock-firmware.md)):

| | The pack's image | The designer's current image |
| --- | --- | --- |
| Network | `XW_Drone_WiFi` | `Drone_WiFi` |
| Page | `http://192.168.4.1:8080` | `http://192.168.4.1` |
| Motor PWM | 78 kHz | 25 kHz |
| Where | `firmware/binaries/XW-Drone.ino.merged.bin` in a buyer's republication of the pack: <https://github.com/maggo1404/ESP32-Mini-Drone-Kit-Documentation> | the download page of <http://docs.cherglowtech.com/> (E1 Mini, downloads) |
| Check | MD5 `13bc7ee295e952f61b20626a31e79eff`, 4 194 304 bytes | 4 194 304 bytes |
| We have read | its source, completely | nothing: only the designer's pages about it |

**This guide uses the pack's image**, because it matches the vendor's printed sheet and it is
the one whose behaviour we read. Every instruction below that names `XW_Drone_WiFi` or `:8080`
means that image. The designer's current image is the better firmware on paper (lower PWM
frequency, later fixes) and is made for the designer's own board; ours is a relabelled copy,
so it should work, and nobody here has checked. If you flash it, follow the designer's manual
for it, not this page.

Neither file is in this repository (see
[reverse-engineering/05-licence.md](reverse-engineering/05-licence.md)). Download it yourself
and check the MD5:

```sh
md5 ~/Downloads/XW-Drone.ino.merged.bin
```

## Part A. DevKit alone, on its USB cable

The DevKit is **not** on the drone board. Nothing is connected to it but USB.

### 1. Find the port

```sh
ls /dev/cu.*          # with the DevKit unplugged
ls /dev/cu.*          # again, plugged in: the new entry is the port
```

Expect `/dev/cu.usbserial-XXXX` (Apple's driver) or `/dev/cu.wchusbserial...`. No new entry:
the cable is charge-only (the most common cause), or the USB chip is one that macOS does not
claim ([12-troubleshooting.md](12-troubleshooting.md)).

### 2. Ask the chip what it is

```sh
espflash board-info --port /dev/cu.usbserial-XXXX
```

It must say **esp32** (not esp32s3, not esp32c3) and give the flash size, normally 4 MB. This
is the software answer to "is the listing right about the S3". If the tool cannot connect,
hold the DevKit's BOOT button while it tries.

### 3. Before anything is written: what does it ship with?

Look at your phone's Wi-Fi list with the DevKit powered. Write down what appears:
`XW_Drone_WiFi` (already flashed by the seller), `ESP_XXXXXX` (factory test program), or
nothing. It settles an open point.

### 4. Back it up, twice

```sh
./scripts/backup-flash.sh /dev/cu.usbserial-XXXX
./scripts/backup-flash.sh /dev/cu.usbserial-XXXX
shasum -a 256 backups/*.bin
```

Each read takes a few minutes and lands in `backups/` (ignored by git). The two hashes must be
equal: a serial read can drop bytes, and a backup you cannot trust is not a backup. Keep the
file. `./scripts/restore-flash.sh backups/<file>.bin` puts the DevKit back exactly as it
came.

### 5. Write the stock image

```sh
./scripts/restore-flash.sh ~/Downloads/XW-Drone.ino.merged.bin /dev/cu.usbserial-XXXX
```

It is a full image written at address 0x0 (`espflash write-bin 0x0`). The vendor sheet's
"address 0x0000" is the same thing in their Windows tool. A full image erases everything,
including stored calibration.

### 6. Prove it

```sh
./scripts/monitor.sh /dev/cu.usbserial-XXXX
```

Press the EN button. The firmware prints its start-up text (partly in Chinese). It starts its
network before it looks for the sensor, and there is no sensor connected yet, so it may stop
there or print errors `[measure]`: either is fine. On the phone, the network `XW_Drone_WiFi`
appears (password `12345678`). That is enough: the DevKit works, the flash
worked, and its motor pins are now driven by a real firmware.

Unplug it. Now it may meet the board: manual step D3, then the motors (E1), then the bench
checks with our firmware ([06](06-flash-our-firmware.md), [07](07-bench-bring-up.md)).

## Part B. Fly it once

Only after [07-bench-bring-up.md](07-bench-bring-up.md) has passed with every motor on the
right corner turning the right way, and with the battery strap, bumper and propellers on
(manual, chapter F).

### 1. Put the stock image back

Our firmware was on the DevKit for the bench checks. **Battery unplugged, propellers off**,
USB only:

```sh
./scripts/restore-flash.sh ~/Downloads/XW-Drone.ino.merged.bin
```

### 2. Calibrate, propellers still off

1. Drone on a level table, still. Unplug USB. Plug the battery in and do not touch the drone
   for five seconds: it measures its gyro at start-up.
2. Phone: join `XW_Drone_WiFi`, password `12345678`. The phone will say the network has no
   internet: stay on it. Turn mobile data off if the page does not load.
3. Browser: `http://192.168.4.1:8080` (type the `http://` and the colon).
4. Press the debug button, type `ca`, send. The prompts are in Chinese; it asks for six
   positions, eight seconds apart: **level, nose up, nose down, right side down, left side
   down, upside down**. Hold each still until the next prompt.
5. Put the drone level and type `ps`. Roll and pitch within 0.5 degrees is good, within 2
   acceptable, above 5 do it again (the designer's rule).

**Do not type `mfr`, `mfl`, `mrr` or `mrl` with propellers on, ever.** Those run a motor at
full power for three seconds with no way to stop it. With propellers off they are a valid test
if the drone is held down; our bench app does the same job at low power and is the one to use.

### 3. The air test, held down

Propellers on (A on front left and rear right, B on front right and rear left, as proven in
[07](07-bench-bring-up.md)). Hold the drone down firmly by the battery bracket from below, arm
out of the plane of the propellers, glasses on. Unlock, raise the throttle a little: **all
four must blow air downwards**, and the drone must push up against your hand, evenly. A corner
that pulls down has the wrong propeller. Lock.

### 4. Hover

A clear room, a soft floor if possible, nobody else near, doors closed. Drone on the floor two
metres from you, tail towards you.

1. Unlock. The propellers start turning.
2. Raise the left stick slowly until the drone gets light, then a little more: it lifts.
   Left and right on that stick turn it. The right stick tilts it forwards, backwards and
   sideways.
3. Keep it under half a metre. Small movements.
4. To land, lower the throttle **slowly**. Then lock.

What to know about this firmware before flying it:

- **If the phone loses the page, the drone keeps the last stick positions for 8 seconds**,
  then descends over 10 more. Stay close enough to grab the battery lead or throw a towel
  over it. This is the main reason to stay low and indoors.
- It refuses to unlock under 3.5 V or with the throttle above 5 percent.
- It holds its level reference only as well as the gyro does during the flight: land, wait
  five seconds, take off again if it starts to lean.
- Heading drifts. There is no compass.

If it flips at once: a motor on the wrong corner, a propeller of the wrong kind, or the sensor
module turned. If it drifts steadily: recalibrate on a truly level surface; the designer has a
four-minute video on exactly this ([sources.md](sources.md), V3). Everything else:
[12-troubleshooting.md](12-troubleshooting.md).

Then: battery out, propellers off, and on to our firmware on the rig
([08-tether-rig.md](08-tether-rig.md)).
