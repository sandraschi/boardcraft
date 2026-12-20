# KiCad PIC programmer demo (fixture)

Copied from KiCad 10 stock demo `demos/pic_programmer`. The board is a JDM PIC programmer
with sockets for a PIC12C508A and a PIC16F54, a 74HC125 buffer, and an LT1373 13 V boost
converter. Schematic and board are both present.

Checked on this machine with KiCad 10: ERC 0 violations, DRC 0 violations, 0 unconnected.

BoardCraft simulation is analog SPICE. BetterSPICE can import the schematic (66 parts,
0 errors), but the PIC chips, the 74HC125, and the LT1373 have no SPICE models, so the
transient run stops. The rectifier demo is the sample that can be simulated end to end.

Do not treat as a production design; ship only as a sample fixture.
