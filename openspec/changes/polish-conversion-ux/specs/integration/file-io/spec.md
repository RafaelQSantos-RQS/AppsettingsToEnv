# Spec Delta

## ADDED Requirements

### Requirement: Accept common JSON file variants
The system SHALL accept a selected JSON file that begins with a UTF-8 BOM or has surrounding whitespace, normalizing it before conversion.

#### Scenario: File has a UTF-8 BOM
- **WHEN** the selected file begins with a UTF-8 BOM
- **THEN** the conversion succeeds without a BOM parse error

#### Scenario: File has surrounding whitespace
- **WHEN** the selected file has leading or trailing whitespace
- **THEN** the conversion succeeds as if the whitespace were absent
