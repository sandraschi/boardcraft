# KiCad ColdFire development board demo (fixture)

Taken from KiCad 10 stock demo `demos/kit-dev-coldfire-xilinx_5213`. The board carries a
Freescale MCF5213 ColdFire microcontroller, a Xilinx XCR3256 CPLD, three serial ports, and
a CAN transceiver. The schematic is hierarchical: MCU sheet, I/O sheet, and Xilinx sheet.

Board footprints that have a KiCad 10 library match now name those libraries. Custom
footprints stay in `kit-dev-coldfire`. Standard schematic symbols now name Device, power,
Connector, Connector_Generic, Switch, Jumper, 74xx, 74xGxx, Interface_UART, and
Transistor_BJT. The MCF5213, the CPLD, JUMPER_TRIPLE, JACK_2P, MC34064P, PCA82C251, and
LT1129_QPACK stay in the project library. Embedded symbol drawings keep the original pin
spacing so the wires stay connected.

Checked on this machine with KiCad 10: ERC 0 violations. DRC with schematic parity
reported 0 errors, 0 unconnected, 0 parity problems, and 146 footprint-library warnings
because the embedded copper still differs from the current library copies.

BoardCraft simulation is analog SPICE. BetterSPICE can import the schematic, but the
ColdFire MCU, the CPLD, and the serial transceivers have no SPICE models, and several
charge-pump nets have no DC path to ground, so the transient run cannot finish.

Do not treat as a production design; ship only as a sample fixture.
