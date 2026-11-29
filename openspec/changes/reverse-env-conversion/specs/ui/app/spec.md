# Spec Delta

## ADDED Requirements

### Requirement: Direction auto-detection
The system SHALL detect the conversion direction from the input: text beginning with `{` or `[` uses JSON-to-ENV, and other non-empty text uses ENV-to-JSON. Empty input SHALL use JSON-to-ENV.

#### Scenario: JSON input detected
- **WHEN** the user pastes text starting with `{`
- **THEN** the left pane is labelled `appsettings.json` and the right pane `ENV`

#### Scenario: ENV input detected
- **WHEN** the user pastes text starting with `KEY=value`
- **THEN** the left pane is labelled `ENV` and the right pane `appsettings.json`

### Requirement: Empty-state pane labels
The system SHALL label the panes "Input" and "Output" while the input is empty, and SHALL switch to the detected format labels once content is present.

#### Scenario: Empty input
- **WHEN** the input is empty
- **THEN** the panes are labelled "Input" and "Output"

#### Scenario: Format detected
- **WHEN** the user types the first character of JSON or ENV
- **THEN** the pane labels change to the detected formats

## MODIFIED Requirements

### Requirement: Input pane controls
The input pane SHALL provide a single "Load file" button that accepts JSON and ENV files, plus a "Clear" button.

#### Scenario: Upload button present
- **WHEN** the input pane is displayed
- **THEN** a "Load file" icon button is visible in the input pane footer

#### Scenario: Upload accepts both formats
- **WHEN** the user clicks "Load file"
- **THEN** the dialog accepts `.json`, `.env` and `.txt` files regardless of the current direction

#### Scenario: Clear button present
- **WHEN** the input pane is displayed
- **THEN** a "Clear" icon button is visible in the input pane footer

### Requirement: Output pane controls
The output pane SHALL provide a "Copy" button and a "Save as .env" button when converting JSON-to-ENV, or a "Save as .json" button when converting ENV-to-JSON.

#### Scenario: Copy button present
- **WHEN** the output pane is displayed
- **THEN** a "Copy" icon button is visible in the output pane footer

#### Scenario: Save button present
- **WHEN** the output pane is displayed
- **THEN** a save icon button with a visible label is present in the output pane footer

#### Scenario: Save label follows direction
- **WHEN** the input is ENV text
- **THEN** the save button label is "Save as .json"
