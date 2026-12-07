# KiCad rectifier demo (fixture)

Copied from KiCad 10 stock demo `demos/simulation/rectifier` (GPL). Used for ERC and BetterSPICE import in BoardCraft tests.

Do not treat as production design; ship only as a regression fixture.
Modified for BoardCraft (2026-12-07): a `PWR_FLAG` symbol was added on the ground net, so ERC no longer reports "Input Power pin not driven". Nothing else was changed.
