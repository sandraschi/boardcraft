# Saschirob electronics (sub-hub)

Electrical dogfood for the Vienna open humanoid line. **BoardCraft** owns sign-off; **robotcraft** owns the studio; **rust-saschirob-mcp** is archived (local read-only checkout).

## How it hangs together

Same diagram as Help Center → **Ecosystem** → **Fleet map**. Short form:

```text
norirobotics-mcp (reference)
        |
robotcraft (studio, fab/sim ingest)  <---  rust-saschirob-mcp (tombstone)
        |
boardcraft: electronics/saschirob-pdu/ --> fixtures/ --> gates --> makercraft (bench)
```

Full map: [../help/FLEET_MAP.md](../help/FLEET_MAP.md)

## Files in this folder

| File | Role |
|------|------|
| [ELECTRICAL_POWER_SCHEMATIC.md](ELECTRICAL_POWER_SCHEMATIC.md) | P2 power, E-stop, Feetech buses |
| [../SASCHIROB_DOGFOOD.md](../SASCHIROB_DOGFOOD.md) | Operator commands and demo id |

KiCad project: [../../electronics/saschirob-pdu/](../../electronics/saschirob-pdu/)

Retirement lineage: `robotcraft/docs/lineage/RUST_SASCHIROB_MCP_RETIREMENT.md`