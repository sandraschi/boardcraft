# Fleet map: BoardCraft in the Saschirob stack

How **BoardCraft** sits between digital design, the robot studio, and the bench after `rust-saschirob-mcp` retirement (read-only tombstone on GitHub and Goliath).

## Diagram (operator view)

```text
                    SASCHIROB / A3-CLASS OPEN STACK (2026-12)

   norirobotics-mcp          Nori URDF, DIY math (no vendor PCBs)
          |
          | reference
          v
   +--------------+   fab + sim ingest (phase 2)    +---------------------+
   |  robotcraft  |<-----------------------------> | rust-saschirob-mcp   |
   |  studio      |   lineage / readonly checkout   | ARCHIVED (GitHub)    |
   +------+-------+                                 +---------------------+
          |  Saschibot fixture, URDF, dojos
          v
   +--------------+   gate pipeline                 +--------------+
   |  boardcraft  | --- ERC, SPICE, DRC, gerbers -> |  makercraft  |
   |              |     BOM + gate summary JSON     |  bench       |
   +------+-------+                                 +--------------+
          |
          | canonical KiCad
          v
   electronics/saschirob-pdu/  ----sync---->  fixtures/saschirob_pdu/
          |                                    demo: saschirob-pdu-01
          v
   docs/saschirob/ELECTRICAL_POWER_SCHEMATIC.md
```

## Gate pipeline (BoardCraft)

```text
  toolchain --> schematic_erc --> simulation_transient --> layout_drc --> fabrication_bom
                  kicad-cli          bspice (optional)       kicad-cli        gerbers + BOM
```

PDU dogfood today: **ERC** on hierarchical schematic; **layout** and **fabrication** stay skipped until `saschirob-pdu.kicad_pcb` exists.

## Mermaid (for docs browsers)

```mermaid
flowchart TB
  subgraph ref [Reference]
    NORI[norirobotics-mcp A3 math and URDF]
  end
  subgraph tomb [Read-only tombstone]
    RSM[rust-saschirob-mcp archived]
  end
  subgraph studio [Robot studio]
    RC[robotcraft]
  end
  subgraph signoff [Electrical sign-off]
    BC[boardcraft gates]
    KICAD[electronics/saschirob-pdu]
    FIX[fixtures/saschirob_pdu]
  end
  subgraph bench [Physical bench]
    MK[makercraft]
  end
  NORI -.-> RC
  RSM -.-> RC
  RC -->|mechanical plan| BC
  KICAD --> FIX
  FIX --> BC
  BC -->|gerbers BOM gates| MK
```

## Where to edit

| You change | Repo / path |
|------------|-------------|
| KiCad PDU | `boardcraft/electronics/saschirob-pdu/` |
| Power architecture spec | `boardcraft/docs/saschirob/` |
| Robot CAD / sim (soon) | `robotcraft` per `docs/lineage/RUST_SASCHIROB_MCP_RETIREMENT.md` |
| Historical MCP + Vredeman assets | read-only `rust-saschirob-mcp` checkout only |

No Rust crate dependencies between crafts; handoffs are **paths and artifacts** only.

## Related help tabs

- **Saschirob PDU** — demo project, sync script, roadmap boards
- **Other Crafts** — MakerCraft, kicad-mcp, LogicCraft