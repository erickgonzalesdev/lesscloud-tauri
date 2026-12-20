# license Specification

## Purpose

Controls when the panel and its catalog services require a valid license, and what a person sees when the check fails.

## Requirements

### Requirement: Development builds bypass the license check
The system SHALL bypass the license check for a development build, when `LESSCLOUD_DEV` is set, or when the process is a catalog service. Setting `LESSCLOUD_LICENSE_ENFORCE` SHALL disable that bypass.

#### Scenario: Development bypass
- **WHEN** the panel starts as a development build and `LESSCLOUD_LICENSE_ENFORCE` is unset
- **THEN** the license status reports that the check is bypassed and the instance is allowed

#### Scenario: Enforce flag
- **WHEN** `LESSCLOUD_LICENSE_ENFORCE` is set
- **THEN** the system requires a license key and a Keygen account even in development

### Requirement: A release without a valid license is refused
The system SHALL refuse normal use when the license is enforced and the key or Keygen account is missing, rejected, or cannot be checked. The health path SHALL report that the instance is unavailable. App and host API calls that require a license SHALL be refused. The license status path SHALL still report the reason.

#### Scenario: Missing license
- **WHEN** a release build starts with no license key or Keygen account
- **THEN** `/up` reports the instance unavailable and the panel shows the license reason instead of the instance pages

#### Scenario: Status remains readable
- **WHEN** the license check has failed
- **THEN** a request for the license status still returns whether the instance is allowed and why
