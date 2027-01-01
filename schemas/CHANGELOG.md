# Changelog

## [0.4.1-alpha](https://github.com/kubeet-labs/ambitwin-backend/compare/schemas-v0.4.0-alpha...schemas-v0.4.1-alpha) (2027-01-01)


### Features

* **members:** list the members of a domain with their names ([#759](https://github.com/kubeet-labs/ambitwin-backend/issues/759)) ([7f94ba0](https://github.com/kubeet-labs/ambitwin-backend/commit/7f94ba030fb8758c8b18ddedd45b76c0082953fc))
* **notification:** keep alerts for 30 days, one per breach ([#761](https://github.com/kubeet-labs/ambitwin-backend/issues/761)) ([7001280](https://github.com/kubeet-labs/ambitwin-backend/commit/7001280f3b159c6dc4c6829e72e95caf1baa1fa6))
* register a building together with its starting thresholds ([#686](https://github.com/kubeet-labs/ambitwin-backend/issues/686)) ([f1db47a](https://github.com/kubeet-labs/ambitwin-backend/commit/f1db47a2874506b2bb99ca31c53ca967ec60fce9))


### Bug Fixes

* answer a dashboard save only once it is stored ([#727](https://github.com/kubeet-labs/ambitwin-backend/issues/727)) ([56fc663](https://github.com/kubeet-labs/ambitwin-backend/commit/56fc66365ed1d34676aadc0d6f09956762b5030d))
* **gateway:** end sessions in Keycloak and check them on every renewal ([#717](https://github.com/kubeet-labs/ambitwin-backend/issues/717)) ([3eb1943](https://github.com/kubeet-labs/ambitwin-backend/commit/3eb1943b1fae2d95453ec91b543209ee6a2c4c0a))
* **gateway:** lock out password guessing and refuse weak passwords ([#716](https://github.com/kubeet-labs/ambitwin-backend/issues/716)) ([84f2205](https://github.com/kubeet-labs/ambitwin-backend/commit/84f2205c4ab11832a0b724a75c062e451e2f6268))
* never leave a domain without an administrator ([#728](https://github.com/kubeet-labs/ambitwin-backend/issues/728)) ([1f55676](https://github.com/kubeet-labs/ambitwin-backend/commit/1f5567633643f823a3402a6fe65f653ffd2d937c))
* **notification:** drop the account name from the preferences route ([#756](https://github.com/kubeet-labs/ambitwin-backend/issues/756)) ([0949d2e](https://github.com/kubeet-labs/ambitwin-backend/commit/0949d2ebbf2500dd9d5368957373002299fb03ad))
* **notification:** push alerts only to current domain members ([#687](https://github.com/kubeet-labs/ambitwin-backend/issues/687)) ([0a4bd63](https://github.com/kubeet-labs/ambitwin-backend/commit/0a4bd636d587dc48ed4c06f62dbbd603d4221ec6))
* refuse readings dated outside the last 14 days ([#726](https://github.com/kubeet-labs/ambitwin-backend/issues/726)) ([757a891](https://github.com/kubeet-labs/ambitwin-backend/commit/757a891f4b32735cdd361406e2fcaeb4c6f1ebbf))
* **telemetry:** refuse device commands outside their range ([#688](https://github.com/kubeet-labs/ambitwin-backend/issues/688)) ([b21a183](https://github.com/kubeet-labs/ambitwin-backend/commit/b21a183231a671990357ec08357ec72e42c2252e))
* **telemetry:** send device commands only to listed addresses ([#711](https://github.com/kubeet-labs/ambitwin-backend/issues/711)) ([a09cd0f](https://github.com/kubeet-labs/ambitwin-backend/commit/a09cd0f06eea3b6de6a2ed6f2a9cc8414935c925))
* **telemetry:** store limits in one statement and refuse a min above the max ([#752](https://github.com/kubeet-labs/ambitwin-backend/issues/752)) ([44b68e1](https://github.com/kubeet-labs/ambitwin-backend/commit/44b68e13babdeb080b1a32ea411159bd70d5f390))
* **tenancy:** answer 400 to an unknown join policy ([#749](https://github.com/kubeet-labs/ambitwin-backend/issues/749)) ([0e5c892](https://github.com/kubeet-labs/ambitwin-backend/commit/0e5c8921f4cc0e405aeea72504c2b366608bf76e))
* **tenancy:** let only its own people into a company-login domain ([#715](https://github.com/kubeet-labs/ambitwin-backend/issues/715)) ([90964f5](https://github.com/kubeet-labs/ambitwin-backend/commit/90964f527c58b14bd49ca326cc1dd01fc84212d2))
* **tenancy:** list subdomains only to members of the parent ([#720](https://github.com/kubeet-labs/ambitwin-backend/issues/720)) ([51aadd7](https://github.com/kubeet-labs/ambitwin-backend/commit/51aadd761832a2f3e8d067eb5fb5fea8f79d5e88))
* **tenancy:** read manager roles from the database ([#709](https://github.com/kubeet-labs/ambitwin-backend/issues/709)) ([e9259f3](https://github.com/kubeet-labs/ambitwin-backend/commit/e9259f3fa86a863980cc89b869a1bca6c25b2a87))
* **twin:** find the owners of a building by id only ([#751](https://github.com/kubeet-labs/ambitwin-backend/issues/751)) ([b51df3a](https://github.com/kubeet-labs/ambitwin-backend/commit/b51df3adee2d0de977ede39587af95df02a526cb))
* **twin:** let only its own editors remove an owner from a building ([#718](https://github.com/kubeet-labs/ambitwin-backend/issues/718)) ([235df21](https://github.com/kubeet-labs/ambitwin-backend/commit/235df218148f605a7b3fe9303fa3361b1b6d89c6))

## [0.4.0-alpha](https://github.com/kubeet-labs/ambitwin-backend/compare/schemas-v0.3.1-alpha...schemas-v0.4.0-alpha) (2026-12-23)


### ⚠ BREAKING CHANGES

* **telemetry:** count Wi-Fi phones per router and area ([#669](https://github.com/kubeet-labs/ambitwin-backend/issues/669))
* remove per-phone Wi-Fi tracking ([#668](https://github.com/kubeet-labs/ambitwin-backend/issues/668))

### Features

* **telemetry:** count Wi-Fi phones per router and area ([#669](https://github.com/kubeet-labs/ambitwin-backend/issues/669)) ([6cf240e](https://github.com/kubeet-labs/ambitwin-backend/commit/6cf240e9cf21e2519ef2fd356a831bb20ef4c4c6))


### Code Refactoring

* remove per-phone Wi-Fi tracking ([#668](https://github.com/kubeet-labs/ambitwin-backend/issues/668)) ([b48e031](https://github.com/kubeet-labs/ambitwin-backend/commit/b48e031ec04a90df27c519bc321cb574d5294ad3))

## [0.3.1-alpha](https://github.com/kubeet-labs/ambitwin-backend/compare/schemas-v0.3.0-alpha...schemas-v0.3.1-alpha) (2026-12-22)


### Features

* **chat:** pin the REST conversation shapes in a shared fixture ([#413](https://github.com/kubeet-labs/ambitwin-backend/issues/413)) ([d2b3460](https://github.com/kubeet-labs/ambitwin-backend/commit/d2b3460a40971de9ff8ca897108a51a1c96c7fa9))
* **dashboard:** let editors choose a building's cards ([#542](https://github.com/kubeet-labs/ambitwin-backend/issues/542)) ([e35402e](https://github.com/kubeet-labs/ambitwin-backend/commit/e35402ea42927c15524d4a6d9c81f07100dfae0a))
* device UI dashboard tracking ([#465](https://github.com/kubeet-labs/ambitwin-backend/issues/465)) ([acdf9d3](https://github.com/kubeet-labs/ambitwin-backend/commit/acdf9d39cdcb1fadc99aa99d35c27e5279ca8203))
* frontend restyling + sensors ([#429](https://github.com/kubeet-labs/ambitwin-backend/issues/429)) ([69330ce](https://github.com/kubeet-labs/ambitwin-backend/commit/69330cebc6ed857c5ec570ead7ba217d2c2c0352))
* **frontend:** read contracts from a synced copy ([#634](https://github.com/kubeet-labs/ambitwin-backend/issues/634)) ([7ba310a](https://github.com/kubeet-labs/ambitwin-backend/commit/7ba310ad3dadfe71213258685b7b0c799434d058))
* live WiFi device positions in the dashboard ([#494](https://github.com/kubeet-labs/ambitwin-backend/issues/494)) ([ef0f775](https://github.com/kubeet-labs/ambitwin-backend/commit/ef0f7754cd7951c5df19d9656ed669d2a9ef6918))
* router simulator ([#440](https://github.com/kubeet-labs/ambitwin-backend/issues/440)) ([877bfe0](https://github.com/kubeet-labs/ambitwin-backend/commit/877bfe04a6581d29048ab02c812f2ae4fd375e7b))
* **telemetry:** one value per reading, min/max limits ([#526](https://github.com/kubeet-labs/ambitwin-backend/issues/526)) ([a0f9dec](https://github.com/kubeet-labs/ambitwin-backend/commit/a0f9dec9331c21be1da090f800e46a59afeacc23))
* wireless device counting ([#402](https://github.com/kubeet-labs/ambitwin-backend/issues/402)) ([235d836](https://github.com/kubeet-labs/ambitwin-backend/commit/235d83648419575129507fe13e4b2e61b76ff92b))


### Bug Fixes

* alert preferences ([#415](https://github.com/kubeet-labs/ambitwin-backend/issues/415)) ([f0bcec9](https://github.com/kubeet-labs/ambitwin-backend/commit/f0bcec9d69079613b63b8f94732bc7626a2e60c1))
* commons and project structure ([#383](https://github.com/kubeet-labs/ambitwin-backend/issues/383)) ([05b9fc1](https://github.com/kubeet-labs/ambitwin-backend/commit/05b9fc1ae0e51f0f05438aff17e73756a84ff7fb))
* **dashboard:** check access to building preferences ([#543](https://github.com/kubeet-labs/ambitwin-backend/issues/543)) ([5f1cba1](https://github.com/kubeet-labs/ambitwin-backend/commit/5f1cba1977d56e0536a2c92a1b044b11ff6f5246))
* **deps:** bump serde_json for RUSTSEC-2026-0649 ([#573](https://github.com/kubeet-labs/ambitwin-backend/issues/573)) ([fe66395](https://github.com/kubeet-labs/ambitwin-backend/commit/fe66395edd76e1fe6db8b7494806755ff43dff85))
* **deps:** update rust crate base64 to 0.23 ([#649](https://github.com/kubeet-labs/ambitwin-backend/issues/649)) ([624629f](https://github.com/kubeet-labs/ambitwin-backend/commit/624629f04de8c0b192cd6a55b78cd1335f71e382))
* harden internal auth in the shared libs ([#568](https://github.com/kubeet-labs/ambitwin-backend/issues/568)) ([d55850f](https://github.com/kubeet-labs/ambitwin-backend/commit/d55850fdb4ffed216fe65b06bb7df79874369f11))
* **notification:** never send an alert to every tenant ([#476](https://github.com/kubeet-labs/ambitwin-backend/issues/476)) ([fbfab31](https://github.com/kubeet-labs/ambitwin-backend/commit/fbfab31bcf68858ce8191f8ed9eb1a81a74aaea0))
* sensor to simulator entanglement ([#431](https://github.com/kubeet-labs/ambitwin-backend/issues/431)) ([a59814c](https://github.com/kubeet-labs/ambitwin-backend/commit/a59814c92195d0528259d123909aaf9e47e33209))
* standardize schemas across the repo ([#408](https://github.com/kubeet-labs/ambitwin-backend/issues/408)) ([112a7cf](https://github.com/kubeet-labs/ambitwin-backend/commit/112a7cfbe7710fb300c01e3059ae4f81a5a8fd9f))

## [0.3.0](https://github.com/kubeet-labs/ambitwin-backend/compare/schemas-v0.2.0...schemas-v0.3.0) (2026-12-22)


### Features

* **frontend:** read contracts from a synced copy ([#634](https://github.com/kubeet-labs/ambitwin-backend/issues/634)) ([7ba310a](https://github.com/kubeet-labs/ambitwin-backend/commit/7ba310ad3dadfe71213258685b7b0c799434d058))


### Bug Fixes

* **deps:** update rust crate base64 to 0.23 ([#649](https://github.com/kubeet-labs/ambitwin-backend/issues/649)) ([624629f](https://github.com/kubeet-labs/ambitwin-backend/commit/624629f04de8c0b192cd6a55b78cd1335f71e382))

## [0.2.0](https://github.com/kubeet-labs/ambitwin-backend/compare/schemas-v0.1.0...schemas-v0.2.0) (2026-12-20)


### Features

* **chat:** pin the REST conversation shapes in a shared fixture ([#413](https://github.com/kubeet-labs/ambitwin-backend/issues/413)) ([d2b3460](https://github.com/kubeet-labs/ambitwin-backend/commit/d2b3460a40971de9ff8ca897108a51a1c96c7fa9))
* **dashboard:** let editors choose a building's cards ([#542](https://github.com/kubeet-labs/ambitwin-backend/issues/542)) ([e35402e](https://github.com/kubeet-labs/ambitwin-backend/commit/e35402ea42927c15524d4a6d9c81f07100dfae0a))
* device UI dashboard tracking ([#465](https://github.com/kubeet-labs/ambitwin-backend/issues/465)) ([acdf9d3](https://github.com/kubeet-labs/ambitwin-backend/commit/acdf9d39cdcb1fadc99aa99d35c27e5279ca8203))
* frontend restyling + sensors ([#429](https://github.com/kubeet-labs/ambitwin-backend/issues/429)) ([69330ce](https://github.com/kubeet-labs/ambitwin-backend/commit/69330cebc6ed857c5ec570ead7ba217d2c2c0352))
* live WiFi device positions in the dashboard ([#494](https://github.com/kubeet-labs/ambitwin-backend/issues/494)) ([ef0f775](https://github.com/kubeet-labs/ambitwin-backend/commit/ef0f7754cd7951c5df19d9656ed669d2a9ef6918))
* router simulator ([#440](https://github.com/kubeet-labs/ambitwin-backend/issues/440)) ([877bfe0](https://github.com/kubeet-labs/ambitwin-backend/commit/877bfe04a6581d29048ab02c812f2ae4fd375e7b))
* **telemetry:** one value per reading, min/max limits ([#526](https://github.com/kubeet-labs/ambitwin-backend/issues/526)) ([a0f9dec](https://github.com/kubeet-labs/ambitwin-backend/commit/a0f9dec9331c21be1da090f800e46a59afeacc23))
* wireless device counting ([#402](https://github.com/kubeet-labs/ambitwin-backend/issues/402)) ([235d836](https://github.com/kubeet-labs/ambitwin-backend/commit/235d83648419575129507fe13e4b2e61b76ff92b))


### Bug Fixes

* alert preferences ([#415](https://github.com/kubeet-labs/ambitwin-backend/issues/415)) ([f0bcec9](https://github.com/kubeet-labs/ambitwin-backend/commit/f0bcec9d69079613b63b8f94732bc7626a2e60c1))
* commons and project structure ([#383](https://github.com/kubeet-labs/ambitwin-backend/issues/383)) ([05b9fc1](https://github.com/kubeet-labs/ambitwin-backend/commit/05b9fc1ae0e51f0f05438aff17e73756a84ff7fb))
* **dashboard:** check access to building preferences ([#543](https://github.com/kubeet-labs/ambitwin-backend/issues/543)) ([5f1cba1](https://github.com/kubeet-labs/ambitwin-backend/commit/5f1cba1977d56e0536a2c92a1b044b11ff6f5246))
* **deps:** bump serde_json for RUSTSEC-2026-0649 ([#573](https://github.com/kubeet-labs/ambitwin-backend/issues/573)) ([fe66395](https://github.com/kubeet-labs/ambitwin-backend/commit/fe66395edd76e1fe6db8b7494806755ff43dff85))
* harden internal auth in the shared libs ([#568](https://github.com/kubeet-labs/ambitwin-backend/issues/568)) ([d55850f](https://github.com/kubeet-labs/ambitwin-backend/commit/d55850fdb4ffed216fe65b06bb7df79874369f11))
* **notification:** never send an alert to every tenant ([#476](https://github.com/kubeet-labs/ambitwin-backend/issues/476)) ([fbfab31](https://github.com/kubeet-labs/ambitwin-backend/commit/fbfab31bcf68858ce8191f8ed9eb1a81a74aaea0))
* sensor to simulator entanglement ([#431](https://github.com/kubeet-labs/ambitwin-backend/issues/431)) ([a59814c](https://github.com/kubeet-labs/ambitwin-backend/commit/a59814c92195d0528259d123909aaf9e47e33209))
* standardize schemas across the repo ([#408](https://github.com/kubeet-labs/ambitwin-backend/issues/408)) ([112a7cf](https://github.com/kubeet-labs/ambitwin-backend/commit/112a7cfbe7710fb300c01e3059ae4f81a5a8fd9f))
