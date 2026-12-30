# Ecosystem map

```mermaid
flowchart LR
  UP[MailCraft upstream] -->|rebrand.py, merge| TM[ThoxMail]
  BR[thox-brand-design-system] -->|lockups, green| TM
  TXF[thox-experience-fabric, TXF 5] -->|colour roles| TM
  TM -->|MCP, control channel| AG[Agents an owner connects]
  TM -->|IMAP, SMTP, JMAP, EWS| MS[Your mail servers]
```

| | |
|---|---|
| Parent | THOX.ai software ecosystem |
| Upstream | MailCraft (code), THOX brand library (logos), TXF 5 (colour roles) |
| Downstream | None wired yet. ThoxOS and ThoxWork are candidates through MCP; proposed, not built |
| Data boundary | Mail stays on the owner's computer and their mail servers. No THOX.ai service is in the path |
