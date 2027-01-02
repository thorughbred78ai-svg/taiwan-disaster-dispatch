# Unified Event Format / 統一事件格式

Aligned with OASIS Common Alerting Protocol (CAP) v1.2 field semantics,
plus impact fields for response chaining. References: CAP standard;
Sahana Eden (MIT) design concepts; Ushahidi (AGPL) design inspiration
only — no code copied. Not an official warning format issuance.

## JSON Schema (draft)
```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "type": "object",
  "required": ["severity"],
  "properties": {
    "identifier": {"type": "string"},
    "sender": {"type": "string"},
    "event_type": {"type": "string", "examples": ["flood"]},
    "severity": {"enum": ["Extreme","Severe","Moderate","Minor","Unknown"]},
    "urgency": {"enum": ["Immediate","Expected","Future","Past","Unknown"]},
    "certainty": {"enum": ["Observed","Likely","Possible","Unlikely","Unknown"]},
    "area": {"type": "string"},
    "effective": {"type": "string", "format": "date-time"},
    "expires": {"type": "string", "format": "date-time"},
    "affected_population": {"type": "number", "minimum": 0},
    "depth_m": {"type": "number", "minimum": 0},
    "confidence": {"type": "number", "minimum": 0, "maximum": 1},
    "human_approved": {"type": "boolean", "default": false},
    "previous_audit_hash": {"type": "string"}
  }
}
```

## Phase thresholds (transparent)
score = severity (Minor 1, Moderate 2, Severe 3, Extreme 4)
+ 0.5 if depth_m >= 0.5, + 0.5 if affected_population >= 1000,
- 0.5 if confidence < 0.5.
Phase: score >= 3 response, >= 2 preparedness, >= 1 watch, else normal.
Missing severity → cannot_judge (not safe). All tasks are drafts behind
a human-approval gate; audit hash chains each decision.

Endpoints: `POST /api/response/from-event`,
`GET /api/response/cap-example` (CAP XML, Exercise status, example.invalid).
