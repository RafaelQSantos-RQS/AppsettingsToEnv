# Spec Delta

## MODIFIED Requirements

### Requirement: Upload JSON file
The system SHALL open a single file dialog accepting `.json`, `.env` and `.txt` files and load the selected file's content into the input pane; the conversion direction is detected from that content.

#### Scenario: File selected
- **WHEN** the user selects a `.json` file in the file dialog
- **THEN** the file content replaces the input pane text
- **THEN** the conversion runs automatically on the loaded content

#### Scenario: ENV file selected
- **WHEN** the user selects a `.env` or `.txt` file in the file dialog
- **THEN** the content is loaded and converted as ENV-to-JSON

#### Scenario: File read error
- **WHEN** the selected file cannot be read
- **THEN** the input pane is cleared
- **THEN** an error status is displayed

#### Scenario: User cancels dialog
- **WHEN** the user cancels the file dialog
- **THEN** no action is taken

## ADDED Requirements

### Requirement: Reverse-direction save
When converting ENV-to-JSON, the system SHALL open the save dialog filtered to `.json`, pre-filled with `appsettings.json`.

#### Scenario: Save a JSON file
- **WHEN** the user saves while converting ENV-to-JSON
- **THEN** the save dialog is filtered to `.json` and pre-filled with `appsettings.json`
