# plugin-host-runtime Specification

## Purpose

How the host loads WASM plugins and constrains what they can reach, including outbound HTTP.

## Requirements

### Requirement: Encrypted Plugin Fetches
The host fetch capability SHALL accept only `https` URLs, for the initial request and for
every redirect hop, and SHALL apply the manifest's declared hosts to each hop.

#### Scenario: Plugin requests a plaintext URL
- **WHEN** a plugin calls the fetch capability with an `http` URL on a declared host
- **THEN** the host returns a network failure without making the request

#### Scenario: Redirect downgrades to plaintext
- **WHEN** a declared host redirects to an `http` URL
- **THEN** the host does not follow it and returns a network failure

### Requirement: Bounded Plugin Fetches
The host SHALL bound each fetch by redirect count, connect time, total time, and response
body size.

#### Scenario: Too many redirects
- **WHEN** a request is redirected more than 10 times
- **THEN** the fetch fails

#### Scenario: Server stalls
- **WHEN** a server does not complete a response within the request timeout
- **THEN** the fetch fails

#### Scenario: Oversized response
- **WHEN** a response body exceeds 10 MiB
- **THEN** the fetch fails without buffering the remainder
