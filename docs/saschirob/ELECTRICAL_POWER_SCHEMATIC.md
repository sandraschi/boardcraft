# Saschirob Electrical & Power Distribution Schematic

**Status:** P2 Electrical Engineering Specification (2026-10-28)  
**Target:** TU Wien Electrical Engineering & Safety Review  
**Grounding:** High-current DC distribution, 4-tier voltage isolation, hardwired E-Stop safety loop  
**KiCad (dogfood):** hierarchical schematic in [`electronics/saschirob-pdu/`](../../electronics/saschirob-pdu/); gates via [`docs/SASCHIROB_DOGFOOD.md`](../SASCHIROB_DOGFOOD.md)

---

## 1. Single-Line Power Architecture Diagram

```
[25.6V nominal ("24V-class") 20Ah LiFePO4 Battery Pack (512 Wh design target, 40A BMS)]
                           │
                 [40A ANL Main Fuse]
                           │
                 [Main Power Switch (SPST 60A)]
                           │
                 [Hardware Emergency Stop (Mushroom NC Contact)]
                           │
         ┌─────────────────┴─────────────────┐
         ▼                                   ▼
 [Safety Relay / Contactor]        [E-Stop Sensing Circuit] ──> MCU GPIO Pin (Active LOW)
         │ (Active 24V Bus)
         ├────────────────────────────────────────┬───────────────────────────────────────┐
         ▼                                        ▼                                       ▼
[12V / 20A Buck Regulator]               [19V / 8A Buck Regulator]               [5.1V / 5A Buck Regulator]
(Mean Well / Pololu Synchronous)         (Isolated DC-DC for Host Compute)       (Logic, Sensors & Radios)
         │                                        │                                       │
         ├──────────────────────┐                 ▼                                       ▼
         ▼                      ▼         [Host Mini-PC / GPD Duo / NUC]           [MCU, USB Hub, LiDAR, IMU]
[Left Feetech Bus]    [Right Feetech Bus] (19V DC input jack)                     (Isolated 5V Rail)
(7x STS3215/3095)     (7x STS3215/3095)
(Blade Fuse: 10A)     (Blade Fuse: 10A)
```

---

## 2. Subsystem Power Budget

| Subsystem | Components | Nominal Voltage | Max Current | Avg Power | Fuse Rating |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Energy Storage** | 8S 25.6V LiFePO4 (20 Ah pack with Bluetooth BMS) | 25.6V | 40A max discharge | 512 Wh | 40A ANL Fuse |
| **Actuator Bus Left** | 1x Shoulder STS3095 + 5x STS3215 + 1x Gripper | 12.0V | 7.5A peak stall | 28W (idle: 4W) | 10A Auto Blade |
| **Actuator Bus Right** | 1x Shoulder STS3095 + 5x STS3215 + 1x Gripper | 12.0V | 7.5A peak stall | 28W (idle: 4W) | 10A Auto Blade |
| **Drive Base Wheels** | 2x 200 mm BLDC / Geared Hub Motors (Front Drive) | 24.0V direct | 8.0A peak | 45W cruising | 15A Auto Blade |
| **Mast Lift Motor** | Planetary NEMA 23 / Dual High-Torque STS | 24.0V / 12.0V | 6.0A peak lifting | 60W (lifting only)| 10A Auto Blade |
| **Host Compute** | GPD Duo / Minisforum NUC (Ryzen AI / Intel) | 19.0V | 4.5A peak compute | 35W avg | 7.5A Auto Blade |
| **Sensors & Head** | Visor display, RGB-D Camera, RPLiDAR C1, IMU | 5.1V | 3.2A | 16W avg | 5A Auto Blade |

* **Total Continuous Power Draw:** $\approx 150\text{ W} - 180\text{ W}$ during full mobile bimanual manipulation.
* **Run Time on 512 Wh LiFePO4 Battery:** **$2.8\text{ to }3.5\text{ hours}$** of active mission execution.

---

## 3. Emergency Stop (E-Stop) Dual Safety Loop

1. **Hardware Cutoff (Category 0 Stop):**
   * The mushroom E-stop button uses a mechanical dual-pole normally-closed (NC) latching contact.
   * Pole 1 physically de-energizes the coil of the 24V 60A automotive safety relay, instantly severing power to all actuator buses and the drive base motors within $15\text{ ms}$ (hardware target).
2. **Software Notification (Category 1 Graceful Halt):**
   * Pole 2 signals the microcontroller and host PC via optocoupled digital input.
   * The software watchdog ([`06_hardware_watchdog.py`](file:///D:/Dev/repos/isaac-mcp/pipeline/06_hardware_watchdog.py)) latches an internal software halt, zeroing `/cmd_vel` and logging the timestamp.
   * Host compute remains powered through the isolated 19V rail so telemetry, logs, and cameras remain alive for diagnostic inspection.

---

## 4. Grounding & Noise Suppression (Feetech Serial Bus)

* **Common Ground Plane:** All buck regulator negative outputs tie back to a single central star-ground block adjacent to the battery shunt to eliminate ground loops.
* **TVS Transient Diodes:** 15V bidirectional TVS diodes (SMBJ15CA) installed on the 12V servo bus lines absorb inductive voltage spikes during sudden motor braking.
* **Ferrite Chokes:** Placed on the 1 Mbps half-duplex UART communication lines entering the torso to prevent EMF interference from the mast lift motor.
