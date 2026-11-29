# Spec Delta

## ADDED Requirements

### Requirement: Convert ENV lines back to JSON
The system SHALL parse `KEY=value` lines into a nested JSON object, using `__` as the key separator and converting objects whose keys are contiguous indices from `0` into arrays.

#### Scenario: Nested keys become objects
- **WHEN** the input contains `ConnectionStrings__Default=Server=db`
- **THEN** the JSON output contains `"ConnectionStrings": { "Default": "Server=db" }`

#### Scenario: Contiguous indices become an array
- **WHEN** the input contains `AllowedHosts__0=a` and `AllowedHosts__1=b`
- **THEN** the JSON output contains `"AllowedHosts": ["a", "b"]`

#### Scenario: Sparse indices stay an object
- **WHEN** the input contains `Items__0=a` and `Items__2=c`
- **THEN** the JSON output contains `"Items": { "0": "a", "2": "c" }`

### Requirement: Infer value types when converting ENV
The system SHALL map `true`/`false` to JSON booleans and numeric text to JSON numbers; all other values SHALL remain strings. Escape sequences SHALL remain literal text.

#### Scenario: Boolean and numeric values
- **WHEN** the input contains `Enabled=true` and `Port=8080`
- **THEN** the JSON output contains `"Enabled": true` and `"Port": 8080`

#### Scenario: Escape sequences stay literal
- **WHEN** the input contains `Path=C:\data` or `Log=Line 1\nLine 2`
- **THEN** the JSON output keeps those values as literal strings

### Requirement: Accept common ENV syntax and report malformed lines
The system SHALL ignore blank lines and `#` comments, strip an optional `export ` prefix and matching surrounding quotes, and report a line-numbered error when a non-empty line has no `=`.

#### Scenario: Comments and quoted values
- **WHEN** the input contains `# comment`, an empty line and `NAME="a value"`
- **THEN** the JSON output contains only `"NAME": "a value"`

#### Scenario: Malformed line
- **WHEN** a non-empty, non-comment line has no `=`
- **THEN** an error naming that line number is displayed near the input
