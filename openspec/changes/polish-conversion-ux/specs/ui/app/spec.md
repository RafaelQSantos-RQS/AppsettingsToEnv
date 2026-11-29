# Spec Delta

## MODIFIED Requirements

### Requirement: Status messages
The system SHALL display status messages in a single bar at the bottom of the window. Each message SHALL carry an icon and a kind (success, error or info), and SHALL be cleared when the input changes.

#### Scenario: Copy success status
- **WHEN** the user clicks Copy and clipboard write succeeds
- **THEN** the bottom bar displays "Copied!" with a success icon

#### Scenario: Copy failure status
- **WHEN** the clipboard write fails
- **THEN** the bottom bar displays the error message with an error icon

#### Scenario: Status clears on edit
- **WHEN** a status message is displayed and the user edits the input
- **THEN** the bottom bar is empty

## ADDED Requirements

### Requirement: Primary action hierarchy
The system SHALL give Copy one visually distinct primary button with a visible label, while Save and the input-pane actions remain secondary.

#### Scenario: Copy is the primary action
- **WHEN** the output pane is displayed
- **THEN** Copy is the only filled button and its label is visible

#### Scenario: Secondary actions are not filled
- **WHEN** the output pane is displayed
- **THEN** Save uses the secondary style with a visible label

### Requirement: Control grouping and spacing
The system SHALL group each pane's title, editor and inline error inside one bounded region, and SHALL keep at least 8px between adjacent buttons.

#### Scenario: Pane controls form one region
- **WHEN** a pane is displayed
- **THEN** its title and editor share the same bordered region

#### Scenario: Button spacing
- **WHEN** two action buttons sit next to each other
- **THEN** the gap between them is at least 8px

### Requirement: Visible control labels
The system SHALL show a visible text label on every button except the About popup's Close control, which uses the universally understood X glyph.

#### Scenario: Named controls
- **WHEN** any pane or the About popup is displayed
- **THEN** every button except Close shows an icon and a text label

#### Scenario: Close control
- **WHEN** the About popup is displayed
- **THEN** its close control is a single X glyph
