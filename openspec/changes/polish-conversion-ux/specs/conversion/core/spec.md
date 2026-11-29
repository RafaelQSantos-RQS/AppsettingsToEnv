# Spec Delta

## MODIFIED Requirements

### Requirement: Report invalid JSON
The system SHALL display an actionable parser error next to the input pane when the input is not valid JSON, and SHALL keep the output pane free of error text.

#### Scenario: Malformed JSON input
- **WHEN** input is not valid JSON
- **THEN** a message next to the input displays "Invalid JSON — <parser error including line/column>"
- **THEN** the output pane contains no conversion result and no error text

#### Scenario: Input becomes valid again
- **WHEN** the user corrects the JSON
- **THEN** the error message is removed
- **THEN** the conversion result appears in the output pane
