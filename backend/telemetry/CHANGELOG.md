# Changelog

## [0.7.1-alpha](https://github.com/kubeet-labs/ambitwin-backend/compare/telemetry-v0.7.0-alpha...telemetry-v0.7.1-alpha) (2027-01-01)


### Features

* register a building together with its starting thresholds ([#686](https://github.com/kubeet-labs/ambitwin-backend/issues/686)) ([f1db47a](https://github.com/kubeet-labs/ambitwin-backend/commit/f1db47a2874506b2bb99ca31c53ca967ec60fce9))


### Bug Fixes

* reconnect telemetry and notification to Redis ([#722](https://github.com/kubeet-labs/ambitwin-backend/issues/722)) ([9301a13](https://github.com/kubeet-labs/ambitwin-backend/commit/9301a13f961792fc6e4a19a37361dacf98cac13b))
* refuse readings dated outside the last 14 days ([#726](https://github.com/kubeet-labs/ambitwin-backend/issues/726)) ([757a891](https://github.com/kubeet-labs/ambitwin-backend/commit/757a891f4b32735cdd361406e2fcaeb4c6f1ebbf))
* start the stack and register users on a clean clone ([#672](https://github.com/kubeet-labs/ambitwin-backend/issues/672)) ([daa34ea](https://github.com/kubeet-labs/ambitwin-backend/commit/daa34ea113cfad7beb3afdb5fe3e32cedab29ab1))
* **telemetry:** give each tp-simulator action its own path ([#685](https://github.com/kubeet-labs/ambitwin-backend/issues/685)) ([83c6787](https://github.com/kubeet-labs/ambitwin-backend/commit/83c6787a61e3c2e5aa99c63eb19d454edc85fabf))
* **telemetry:** refuse device commands outside their range ([#688](https://github.com/kubeet-labs/ambitwin-backend/issues/688)) ([b21a183](https://github.com/kubeet-labs/ambitwin-backend/commit/b21a183231a671990357ec08357ec72e42c2252e))
* **telemetry:** remember a building's domains per caller ([#713](https://github.com/kubeet-labs/ambitwin-backend/issues/713)) ([16c3581](https://github.com/kubeet-labs/ambitwin-backend/commit/16c358104511c3455ff0380b45157c5573be39e7))
* **telemetry:** send device commands only to listed addresses ([#711](https://github.com/kubeet-labs/ambitwin-backend/issues/711)) ([a09cd0f](https://github.com/kubeet-labs/ambitwin-backend/commit/a09cd0f06eea3b6de6a2ed6f2a9cc8414935c925))
* **telemetry:** store limits in one statement and refuse a min above the max ([#752](https://github.com/kubeet-labs/ambitwin-backend/issues/752)) ([44b68e1](https://github.com/kubeet-labs/ambitwin-backend/commit/44b68e13babdeb080b1a32ea411159bd70d5f390))

## [0.7.0-alpha](https://github.com/kubeet-labs/ambitwin-backend/compare/telemetry-v0.6.1-alpha...telemetry-v0.7.0-alpha) (2026-12-23)


### ⚠ BREAKING CHANGES

* **telemetry:** count Wi-Fi phones per router and area ([#669](https://github.com/kubeet-labs/ambitwin-backend/issues/669))
* remove per-phone Wi-Fi tracking ([#668](https://github.com/kubeet-labs/ambitwin-backend/issues/668))

### Features

* **telemetry:** count Wi-Fi phones per router and area ([#669](https://github.com/kubeet-labs/ambitwin-backend/issues/669)) ([6cf240e](https://github.com/kubeet-labs/ambitwin-backend/commit/6cf240e9cf21e2519ef2fd356a831bb20ef4c4c6))


### Code Refactoring

* remove per-phone Wi-Fi tracking ([#668](https://github.com/kubeet-labs/ambitwin-backend/issues/668)) ([b48e031](https://github.com/kubeet-labs/ambitwin-backend/commit/b48e031ec04a90df27c519bc321cb574d5294ad3))

## [0.6.1-alpha](https://github.com/kubeet-labs/ambitwin-backend/compare/telemetry-v0.6.0-alpha...telemetry-v0.6.1-alpha) (2026-12-22)


### Features

* **ci:** tag every image with the stack version ([#632](https://github.com/kubeet-labs/ambitwin-backend/issues/632)) ([36ccab1](https://github.com/kubeet-labs/ambitwin-backend/commit/36ccab170ba702bf96ff30df624720c65dd77be0))
* **dashboard:** let editors choose a building's cards ([#542](https://github.com/kubeet-labs/ambitwin-backend/issues/542)) ([e35402e](https://github.com/kubeet-labs/ambitwin-backend/commit/e35402ea42927c15524d4a6d9c81f07100dfae0a))
* device UI dashboard tracking ([#465](https://github.com/kubeet-labs/ambitwin-backend/issues/465)) ([acdf9d3](https://github.com/kubeet-labs/ambitwin-backend/commit/acdf9d39cdcb1fadc99aa99d35c27e5279ca8203))
* floor plans building creation ([#390](https://github.com/kubeet-labs/ambitwin-backend/issues/390)) ([7166581](https://github.com/kubeet-labs/ambitwin-backend/commit/716658189acfc78975d7e8f6243edc9311b7f0c7))
* frontend restyling + sensors ([#429](https://github.com/kubeet-labs/ambitwin-backend/issues/429)) ([69330ce](https://github.com/kubeet-labs/ambitwin-backend/commit/69330cebc6ed857c5ec570ead7ba217d2c2c0352))
* **infra:** dev suite infrastructure improvement  ([#420](https://github.com/kubeet-labs/ambitwin-backend/issues/420)) ([428b0e0](https://github.com/kubeet-labs/ambitwin-backend/commit/428b0e0d3acc1d69f4df3c4a54b2221062756a90))
* live WiFi device positions in the dashboard ([#494](https://github.com/kubeet-labs/ambitwin-backend/issues/494)) ([ef0f775](https://github.com/kubeet-labs/ambitwin-backend/commit/ef0f7754cd7951c5df19d9656ed669d2a9ef6918))
* router simulator ([#440](https://github.com/kubeet-labs/ambitwin-backend/issues/440)) ([877bfe0](https://github.com/kubeet-labs/ambitwin-backend/commit/877bfe04a6581d29048ab02c812f2ae4fd375e7b))
* **telemetry:** one value per reading, min/max limits ([#526](https://github.com/kubeet-labs/ambitwin-backend/issues/526)) ([a0f9dec](https://github.com/kubeet-labs/ambitwin-backend/commit/a0f9dec9331c21be1da090f800e46a59afeacc23))
* wireless device counting ([#402](https://github.com/kubeet-labs/ambitwin-backend/issues/402)) ([235d836](https://github.com/kubeet-labs/ambitwin-backend/commit/235d83648419575129507fe13e4b2e61b76ff92b))


### Bug Fixes

* alert preferences ([#415](https://github.com/kubeet-labs/ambitwin-backend/issues/415)) ([f0bcec9](https://github.com/kubeet-labs/ambitwin-backend/commit/f0bcec9d69079613b63b8f94732bc7626a2e60c1))
* **ci:** tear down integration stacks when tests fail ([#466](https://github.com/kubeet-labs/ambitwin-backend/issues/466)) ([83f4264](https://github.com/kubeet-labs/ambitwin-backend/commit/83f42645547ba901109d11077e8c17025cb28878))
* commit registration offsets only after the work is done ([#478](https://github.com/kubeet-labs/ambitwin-backend/issues/478)) ([2328cce](https://github.com/kubeet-labs/ambitwin-backend/commit/2328cce6ede26c65de83b6a827e8e205a5d5375e))
* commons and project structure ([#383](https://github.com/kubeet-labs/ambitwin-backend/issues/383)) ([05b9fc1](https://github.com/kubeet-labs/ambitwin-backend/commit/05b9fc1ae0e51f0f05438aff17e73756a84ff7fb))
* **deps:** bump serde_json for RUSTSEC-2026-0649 ([#573](https://github.com/kubeet-labs/ambitwin-backend/issues/573)) ([fe66395](https://github.com/kubeet-labs/ambitwin-backend/commit/fe66395edd76e1fe6db8b7494806755ff43dff85))
* **deps:** bump url past RUSTSEC-2026-0592 ([#529](https://github.com/kubeet-labs/ambitwin-backend/issues/529)) ([6fb02dd](https://github.com/kubeet-labs/ambitwin-backend/commit/6fb02dd349a977671b152e25d49d0c20d271a1b4))
* **deps:** update telemetry ([#536](https://github.com/kubeet-labs/ambitwin-backend/issues/536)) ([3ce0038](https://github.com/kubeet-labs/ambitwin-backend/commit/3ce00380bf4184cb33a6e273ec70ddc630773058))
* harden internal auth in the shared libs ([#568](https://github.com/kubeet-labs/ambitwin-backend/issues/568)) ([d55850f](https://github.com/kubeet-labs/ambitwin-backend/commit/d55850fdb4ffed216fe65b06bb7df79874369f11))
* key rate limits on the edge's address, drop idle clients ([#472](https://github.com/kubeet-labs/ambitwin-backend/issues/472)) ([b894459](https://github.com/kubeet-labs/ambitwin-backend/commit/b8944590b5c60a5599a7713382dc6e6f3aa47a69))
* make the telemetry and registry dev healthchecks pass ([#432](https://github.com/kubeet-labs/ambitwin-backend/issues/432)) ([970283b](https://github.com/kubeet-labs/ambitwin-backend/commit/970283bfd49fd555566c7b8124a16f241fcc2684))
* metrics catalog ([#422](https://github.com/kubeet-labs/ambitwin-backend/issues/422)) ([a5cab7e](https://github.com/kubeet-labs/ambitwin-backend/commit/a5cab7ec455a5919308b1d98b598be5ef1a2e0b5))
* sensor to simulator entanglement ([#431](https://github.com/kubeet-labs/ambitwin-backend/issues/431)) ([a59814c](https://github.com/kubeet-labs/ambitwin-backend/commit/a59814c92195d0528259d123909aaf9e47e33209))
* standardize schemas across the repo ([#408](https://github.com/kubeet-labs/ambitwin-backend/issues/408)) ([112a7cf](https://github.com/kubeet-labs/ambitwin-backend/commit/112a7cfbe7710fb300c01e3059ae4f81a5a8fd9f))
* **telemetry:** never silently drop alerts after a bad start ([#470](https://github.com/kubeet-labs/ambitwin-backend/issues/470)) ([219b81a](https://github.com/kubeet-labs/ambitwin-backend/commit/219b81a21ba4a81ba480c0339c6b437ede325a57))
* **telemetry:** stop timescale jobs in test postgres ([#585](https://github.com/kubeet-labs/ambitwin-backend/issues/585)) ([4679060](https://github.com/kubeet-labs/ambitwin-backend/commit/46790606cbd45f347034ce5f1f437b2004544307))
* **telemetry:** store a retried batch once ([#474](https://github.com/kubeet-labs/ambitwin-backend/issues/474)) ([fa01361](https://github.com/kubeet-labs/ambitwin-backend/commit/fa01361f1ca2d88942b44ed1ab6abeb108708cce))


### Performance Improvements

* **ci:** faster and smaller CI pipeline ([#586](https://github.com/kubeet-labs/ambitwin-backend/issues/586)) ([675f74c](https://github.com/kubeet-labs/ambitwin-backend/commit/675f74cdabb79210c48ca570f9eec4e869c55432))

## [0.6.0](https://github.com/kubeet-labs/ambitwin-backend/compare/telemetry-v0.5.0...telemetry-v0.6.0) (2026-12-22)


### Features

* **ci:** tag every image with the stack version ([#632](https://github.com/kubeet-labs/ambitwin-backend/issues/632)) ([36ccab1](https://github.com/kubeet-labs/ambitwin-backend/commit/36ccab170ba702bf96ff30df624720c65dd77be0))
* **dashboard:** let editors choose a building's cards ([#542](https://github.com/kubeet-labs/ambitwin-backend/issues/542)) ([e35402e](https://github.com/kubeet-labs/ambitwin-backend/commit/e35402ea42927c15524d4a6d9c81f07100dfae0a))
* device UI dashboard tracking ([#465](https://github.com/kubeet-labs/ambitwin-backend/issues/465)) ([acdf9d3](https://github.com/kubeet-labs/ambitwin-backend/commit/acdf9d39cdcb1fadc99aa99d35c27e5279ca8203))
* floor plans building creation ([#390](https://github.com/kubeet-labs/ambitwin-backend/issues/390)) ([7166581](https://github.com/kubeet-labs/ambitwin-backend/commit/716658189acfc78975d7e8f6243edc9311b7f0c7))
* frontend restyling + sensors ([#429](https://github.com/kubeet-labs/ambitwin-backend/issues/429)) ([69330ce](https://github.com/kubeet-labs/ambitwin-backend/commit/69330cebc6ed857c5ec570ead7ba217d2c2c0352))
* **infra:** dev suite infrastructure improvement  ([#420](https://github.com/kubeet-labs/ambitwin-backend/issues/420)) ([428b0e0](https://github.com/kubeet-labs/ambitwin-backend/commit/428b0e0d3acc1d69f4df3c4a54b2221062756a90))
* live WiFi device positions in the dashboard ([#494](https://github.com/kubeet-labs/ambitwin-backend/issues/494)) ([ef0f775](https://github.com/kubeet-labs/ambitwin-backend/commit/ef0f7754cd7951c5df19d9656ed669d2a9ef6918))
* router simulator ([#440](https://github.com/kubeet-labs/ambitwin-backend/issues/440)) ([877bfe0](https://github.com/kubeet-labs/ambitwin-backend/commit/877bfe04a6581d29048ab02c812f2ae4fd375e7b))
* **telemetry:** one value per reading, min/max limits ([#526](https://github.com/kubeet-labs/ambitwin-backend/issues/526)) ([a0f9dec](https://github.com/kubeet-labs/ambitwin-backend/commit/a0f9dec9331c21be1da090f800e46a59afeacc23))
* wireless device counting ([#402](https://github.com/kubeet-labs/ambitwin-backend/issues/402)) ([235d836](https://github.com/kubeet-labs/ambitwin-backend/commit/235d83648419575129507fe13e4b2e61b76ff92b))


### Bug Fixes

* alert preferences ([#415](https://github.com/kubeet-labs/ambitwin-backend/issues/415)) ([f0bcec9](https://github.com/kubeet-labs/ambitwin-backend/commit/f0bcec9d69079613b63b8f94732bc7626a2e60c1))
* **ci:** tear down integration stacks when tests fail ([#466](https://github.com/kubeet-labs/ambitwin-backend/issues/466)) ([83f4264](https://github.com/kubeet-labs/ambitwin-backend/commit/83f42645547ba901109d11077e8c17025cb28878))
* commit registration offsets only after the work is done ([#478](https://github.com/kubeet-labs/ambitwin-backend/issues/478)) ([2328cce](https://github.com/kubeet-labs/ambitwin-backend/commit/2328cce6ede26c65de83b6a827e8e205a5d5375e))
* commons and project structure ([#383](https://github.com/kubeet-labs/ambitwin-backend/issues/383)) ([05b9fc1](https://github.com/kubeet-labs/ambitwin-backend/commit/05b9fc1ae0e51f0f05438aff17e73756a84ff7fb))
* **deps:** bump serde_json for RUSTSEC-2026-0649 ([#573](https://github.com/kubeet-labs/ambitwin-backend/issues/573)) ([fe66395](https://github.com/kubeet-labs/ambitwin-backend/commit/fe66395edd76e1fe6db8b7494806755ff43dff85))
* **deps:** bump url past RUSTSEC-2026-0592 ([#529](https://github.com/kubeet-labs/ambitwin-backend/issues/529)) ([6fb02dd](https://github.com/kubeet-labs/ambitwin-backend/commit/6fb02dd349a977671b152e25d49d0c20d271a1b4))
* **deps:** update telemetry ([#536](https://github.com/kubeet-labs/ambitwin-backend/issues/536)) ([3ce0038](https://github.com/kubeet-labs/ambitwin-backend/commit/3ce00380bf4184cb33a6e273ec70ddc630773058))
* harden internal auth in the shared libs ([#568](https://github.com/kubeet-labs/ambitwin-backend/issues/568)) ([d55850f](https://github.com/kubeet-labs/ambitwin-backend/commit/d55850fdb4ffed216fe65b06bb7df79874369f11))
* key rate limits on the edge's address, drop idle clients ([#472](https://github.com/kubeet-labs/ambitwin-backend/issues/472)) ([b894459](https://github.com/kubeet-labs/ambitwin-backend/commit/b8944590b5c60a5599a7713382dc6e6f3aa47a69))
* make the telemetry and registry dev healthchecks pass ([#432](https://github.com/kubeet-labs/ambitwin-backend/issues/432)) ([970283b](https://github.com/kubeet-labs/ambitwin-backend/commit/970283bfd49fd555566c7b8124a16f241fcc2684))
* metrics catalog ([#422](https://github.com/kubeet-labs/ambitwin-backend/issues/422)) ([a5cab7e](https://github.com/kubeet-labs/ambitwin-backend/commit/a5cab7ec455a5919308b1d98b598be5ef1a2e0b5))
* sensor to simulator entanglement ([#431](https://github.com/kubeet-labs/ambitwin-backend/issues/431)) ([a59814c](https://github.com/kubeet-labs/ambitwin-backend/commit/a59814c92195d0528259d123909aaf9e47e33209))
* standardize schemas across the repo ([#408](https://github.com/kubeet-labs/ambitwin-backend/issues/408)) ([112a7cf](https://github.com/kubeet-labs/ambitwin-backend/commit/112a7cfbe7710fb300c01e3059ae4f81a5a8fd9f))
* **telemetry:** never silently drop alerts after a bad start ([#470](https://github.com/kubeet-labs/ambitwin-backend/issues/470)) ([219b81a](https://github.com/kubeet-labs/ambitwin-backend/commit/219b81a21ba4a81ba480c0339c6b437ede325a57))
* **telemetry:** stop timescale jobs in test postgres ([#585](https://github.com/kubeet-labs/ambitwin-backend/issues/585)) ([4679060](https://github.com/kubeet-labs/ambitwin-backend/commit/46790606cbd45f347034ce5f1f437b2004544307))
* **telemetry:** store a retried batch once ([#474](https://github.com/kubeet-labs/ambitwin-backend/issues/474)) ([fa01361](https://github.com/kubeet-labs/ambitwin-backend/commit/fa01361f1ca2d88942b44ed1ab6abeb108708cce))


### Performance Improvements

* **ci:** faster and smaller CI pipeline ([#586](https://github.com/kubeet-labs/ambitwin-backend/issues/586)) ([675f74c](https://github.com/kubeet-labs/ambitwin-backend/commit/675f74cdabb79210c48ca570f9eec4e869c55432))

## [0.5.0](https://github.com/kubeet-labs/ambitwin-backend/compare/telemetry-v0.4.0...telemetry-v0.5.0) (2026-12-22)


### Features

* **ci:** tag every image with the stack version ([#632](https://github.com/kubeet-labs/ambitwin-backend/issues/632)) ([36ccab1](https://github.com/kubeet-labs/ambitwin-backend/commit/36ccab170ba702bf96ff30df624720c65dd77be0))
* **dashboard:** let editors choose a building's cards ([#542](https://github.com/kubeet-labs/ambitwin-backend/issues/542)) ([e35402e](https://github.com/kubeet-labs/ambitwin-backend/commit/e35402ea42927c15524d4a6d9c81f07100dfae0a))
* device UI dashboard tracking ([#465](https://github.com/kubeet-labs/ambitwin-backend/issues/465)) ([acdf9d3](https://github.com/kubeet-labs/ambitwin-backend/commit/acdf9d39cdcb1fadc99aa99d35c27e5279ca8203))
* floor plans building creation ([#390](https://github.com/kubeet-labs/ambitwin-backend/issues/390)) ([7166581](https://github.com/kubeet-labs/ambitwin-backend/commit/716658189acfc78975d7e8f6243edc9311b7f0c7))
* frontend restyling + sensors ([#429](https://github.com/kubeet-labs/ambitwin-backend/issues/429)) ([69330ce](https://github.com/kubeet-labs/ambitwin-backend/commit/69330cebc6ed857c5ec570ead7ba217d2c2c0352))
* **infra:** dev suite infrastructure improvement  ([#420](https://github.com/kubeet-labs/ambitwin-backend/issues/420)) ([428b0e0](https://github.com/kubeet-labs/ambitwin-backend/commit/428b0e0d3acc1d69f4df3c4a54b2221062756a90))
* live WiFi device positions in the dashboard ([#494](https://github.com/kubeet-labs/ambitwin-backend/issues/494)) ([ef0f775](https://github.com/kubeet-labs/ambitwin-backend/commit/ef0f7754cd7951c5df19d9656ed669d2a9ef6918))
* router simulator ([#440](https://github.com/kubeet-labs/ambitwin-backend/issues/440)) ([877bfe0](https://github.com/kubeet-labs/ambitwin-backend/commit/877bfe04a6581d29048ab02c812f2ae4fd375e7b))
* **telemetry:** one value per reading, min/max limits ([#526](https://github.com/kubeet-labs/ambitwin-backend/issues/526)) ([a0f9dec](https://github.com/kubeet-labs/ambitwin-backend/commit/a0f9dec9331c21be1da090f800e46a59afeacc23))
* wireless device counting ([#402](https://github.com/kubeet-labs/ambitwin-backend/issues/402)) ([235d836](https://github.com/kubeet-labs/ambitwin-backend/commit/235d83648419575129507fe13e4b2e61b76ff92b))


### Bug Fixes

* alert preferences ([#415](https://github.com/kubeet-labs/ambitwin-backend/issues/415)) ([f0bcec9](https://github.com/kubeet-labs/ambitwin-backend/commit/f0bcec9d69079613b63b8f94732bc7626a2e60c1))
* **ci:** tear down integration stacks when tests fail ([#466](https://github.com/kubeet-labs/ambitwin-backend/issues/466)) ([83f4264](https://github.com/kubeet-labs/ambitwin-backend/commit/83f42645547ba901109d11077e8c17025cb28878))
* commit registration offsets only after the work is done ([#478](https://github.com/kubeet-labs/ambitwin-backend/issues/478)) ([2328cce](https://github.com/kubeet-labs/ambitwin-backend/commit/2328cce6ede26c65de83b6a827e8e205a5d5375e))
* commons and project structure ([#383](https://github.com/kubeet-labs/ambitwin-backend/issues/383)) ([05b9fc1](https://github.com/kubeet-labs/ambitwin-backend/commit/05b9fc1ae0e51f0f05438aff17e73756a84ff7fb))
* **deps:** bump serde_json for RUSTSEC-2026-0649 ([#573](https://github.com/kubeet-labs/ambitwin-backend/issues/573)) ([fe66395](https://github.com/kubeet-labs/ambitwin-backend/commit/fe66395edd76e1fe6db8b7494806755ff43dff85))
* **deps:** bump url past RUSTSEC-2026-0592 ([#529](https://github.com/kubeet-labs/ambitwin-backend/issues/529)) ([6fb02dd](https://github.com/kubeet-labs/ambitwin-backend/commit/6fb02dd349a977671b152e25d49d0c20d271a1b4))
* **deps:** update telemetry ([#536](https://github.com/kubeet-labs/ambitwin-backend/issues/536)) ([3ce0038](https://github.com/kubeet-labs/ambitwin-backend/commit/3ce00380bf4184cb33a6e273ec70ddc630773058))
* harden internal auth in the shared libs ([#568](https://github.com/kubeet-labs/ambitwin-backend/issues/568)) ([d55850f](https://github.com/kubeet-labs/ambitwin-backend/commit/d55850fdb4ffed216fe65b06bb7df79874369f11))
* key rate limits on the edge's address, drop idle clients ([#472](https://github.com/kubeet-labs/ambitwin-backend/issues/472)) ([b894459](https://github.com/kubeet-labs/ambitwin-backend/commit/b8944590b5c60a5599a7713382dc6e6f3aa47a69))
* make the telemetry and registry dev healthchecks pass ([#432](https://github.com/kubeet-labs/ambitwin-backend/issues/432)) ([970283b](https://github.com/kubeet-labs/ambitwin-backend/commit/970283bfd49fd555566c7b8124a16f241fcc2684))
* metrics catalog ([#422](https://github.com/kubeet-labs/ambitwin-backend/issues/422)) ([a5cab7e](https://github.com/kubeet-labs/ambitwin-backend/commit/a5cab7ec455a5919308b1d98b598be5ef1a2e0b5))
* sensor to simulator entanglement ([#431](https://github.com/kubeet-labs/ambitwin-backend/issues/431)) ([a59814c](https://github.com/kubeet-labs/ambitwin-backend/commit/a59814c92195d0528259d123909aaf9e47e33209))
* standardize schemas across the repo ([#408](https://github.com/kubeet-labs/ambitwin-backend/issues/408)) ([112a7cf](https://github.com/kubeet-labs/ambitwin-backend/commit/112a7cfbe7710fb300c01e3059ae4f81a5a8fd9f))
* **telemetry:** never silently drop alerts after a bad start ([#470](https://github.com/kubeet-labs/ambitwin-backend/issues/470)) ([219b81a](https://github.com/kubeet-labs/ambitwin-backend/commit/219b81a21ba4a81ba480c0339c6b437ede325a57))
* **telemetry:** stop timescale jobs in test postgres ([#585](https://github.com/kubeet-labs/ambitwin-backend/issues/585)) ([4679060](https://github.com/kubeet-labs/ambitwin-backend/commit/46790606cbd45f347034ce5f1f437b2004544307))
* **telemetry:** store a retried batch once ([#474](https://github.com/kubeet-labs/ambitwin-backend/issues/474)) ([fa01361](https://github.com/kubeet-labs/ambitwin-backend/commit/fa01361f1ca2d88942b44ed1ab6abeb108708cce))


### Performance Improvements

* **ci:** faster and smaller CI pipeline ([#586](https://github.com/kubeet-labs/ambitwin-backend/issues/586)) ([675f74c](https://github.com/kubeet-labs/ambitwin-backend/commit/675f74cdabb79210c48ca570f9eec4e869c55432))

## [0.4.0](https://github.com/kubeet-labs/ambitwin-backend/compare/telemetry-v0.3.0...telemetry-v0.4.0) (2026-12-20)


### Features

* **ci:** tag every image with the stack version ([#632](https://github.com/kubeet-labs/ambitwin-backend/issues/632)) ([36ccab1](https://github.com/kubeet-labs/ambitwin-backend/commit/36ccab170ba702bf96ff30df624720c65dd77be0))
* **dashboard:** let editors choose a building's cards ([#542](https://github.com/kubeet-labs/ambitwin-backend/issues/542)) ([e35402e](https://github.com/kubeet-labs/ambitwin-backend/commit/e35402ea42927c15524d4a6d9c81f07100dfae0a))
* device UI dashboard tracking ([#465](https://github.com/kubeet-labs/ambitwin-backend/issues/465)) ([acdf9d3](https://github.com/kubeet-labs/ambitwin-backend/commit/acdf9d39cdcb1fadc99aa99d35c27e5279ca8203))
* floor plans building creation ([#390](https://github.com/kubeet-labs/ambitwin-backend/issues/390)) ([7166581](https://github.com/kubeet-labs/ambitwin-backend/commit/716658189acfc78975d7e8f6243edc9311b7f0c7))
* frontend restyling + sensors ([#429](https://github.com/kubeet-labs/ambitwin-backend/issues/429)) ([69330ce](https://github.com/kubeet-labs/ambitwin-backend/commit/69330cebc6ed857c5ec570ead7ba217d2c2c0352))
* **infra:** dev suite infrastructure improvement  ([#420](https://github.com/kubeet-labs/ambitwin-backend/issues/420)) ([428b0e0](https://github.com/kubeet-labs/ambitwin-backend/commit/428b0e0d3acc1d69f4df3c4a54b2221062756a90))
* live WiFi device positions in the dashboard ([#494](https://github.com/kubeet-labs/ambitwin-backend/issues/494)) ([ef0f775](https://github.com/kubeet-labs/ambitwin-backend/commit/ef0f7754cd7951c5df19d9656ed669d2a9ef6918))
* router simulator ([#440](https://github.com/kubeet-labs/ambitwin-backend/issues/440)) ([877bfe0](https://github.com/kubeet-labs/ambitwin-backend/commit/877bfe04a6581d29048ab02c812f2ae4fd375e7b))
* **telemetry:** one value per reading, min/max limits ([#526](https://github.com/kubeet-labs/ambitwin-backend/issues/526)) ([a0f9dec](https://github.com/kubeet-labs/ambitwin-backend/commit/a0f9dec9331c21be1da090f800e46a59afeacc23))
* wireless device counting ([#402](https://github.com/kubeet-labs/ambitwin-backend/issues/402)) ([235d836](https://github.com/kubeet-labs/ambitwin-backend/commit/235d83648419575129507fe13e4b2e61b76ff92b))


### Bug Fixes

* alert preferences ([#415](https://github.com/kubeet-labs/ambitwin-backend/issues/415)) ([f0bcec9](https://github.com/kubeet-labs/ambitwin-backend/commit/f0bcec9d69079613b63b8f94732bc7626a2e60c1))
* **ci:** tear down integration stacks when tests fail ([#466](https://github.com/kubeet-labs/ambitwin-backend/issues/466)) ([83f4264](https://github.com/kubeet-labs/ambitwin-backend/commit/83f42645547ba901109d11077e8c17025cb28878))
* commit registration offsets only after the work is done ([#478](https://github.com/kubeet-labs/ambitwin-backend/issues/478)) ([2328cce](https://github.com/kubeet-labs/ambitwin-backend/commit/2328cce6ede26c65de83b6a827e8e205a5d5375e))
* commons and project structure ([#383](https://github.com/kubeet-labs/ambitwin-backend/issues/383)) ([05b9fc1](https://github.com/kubeet-labs/ambitwin-backend/commit/05b9fc1ae0e51f0f05438aff17e73756a84ff7fb))
* **deps:** bump serde_json for RUSTSEC-2026-0649 ([#573](https://github.com/kubeet-labs/ambitwin-backend/issues/573)) ([fe66395](https://github.com/kubeet-labs/ambitwin-backend/commit/fe66395edd76e1fe6db8b7494806755ff43dff85))
* **deps:** bump url past RUSTSEC-2026-0592 ([#529](https://github.com/kubeet-labs/ambitwin-backend/issues/529)) ([6fb02dd](https://github.com/kubeet-labs/ambitwin-backend/commit/6fb02dd349a977671b152e25d49d0c20d271a1b4))
* **deps:** update telemetry ([#536](https://github.com/kubeet-labs/ambitwin-backend/issues/536)) ([3ce0038](https://github.com/kubeet-labs/ambitwin-backend/commit/3ce00380bf4184cb33a6e273ec70ddc630773058))
* harden internal auth in the shared libs ([#568](https://github.com/kubeet-labs/ambitwin-backend/issues/568)) ([d55850f](https://github.com/kubeet-labs/ambitwin-backend/commit/d55850fdb4ffed216fe65b06bb7df79874369f11))
* key rate limits on the edge's address, drop idle clients ([#472](https://github.com/kubeet-labs/ambitwin-backend/issues/472)) ([b894459](https://github.com/kubeet-labs/ambitwin-backend/commit/b8944590b5c60a5599a7713382dc6e6f3aa47a69))
* make the telemetry and registry dev healthchecks pass ([#432](https://github.com/kubeet-labs/ambitwin-backend/issues/432)) ([970283b](https://github.com/kubeet-labs/ambitwin-backend/commit/970283bfd49fd555566c7b8124a16f241fcc2684))
* metrics catalog ([#422](https://github.com/kubeet-labs/ambitwin-backend/issues/422)) ([a5cab7e](https://github.com/kubeet-labs/ambitwin-backend/commit/a5cab7ec455a5919308b1d98b598be5ef1a2e0b5))
* sensor to simulator entanglement ([#431](https://github.com/kubeet-labs/ambitwin-backend/issues/431)) ([a59814c](https://github.com/kubeet-labs/ambitwin-backend/commit/a59814c92195d0528259d123909aaf9e47e33209))
* standardize schemas across the repo ([#408](https://github.com/kubeet-labs/ambitwin-backend/issues/408)) ([112a7cf](https://github.com/kubeet-labs/ambitwin-backend/commit/112a7cfbe7710fb300c01e3059ae4f81a5a8fd9f))
* **telemetry:** never silently drop alerts after a bad start ([#470](https://github.com/kubeet-labs/ambitwin-backend/issues/470)) ([219b81a](https://github.com/kubeet-labs/ambitwin-backend/commit/219b81a21ba4a81ba480c0339c6b437ede325a57))
* **telemetry:** stop timescale jobs in test postgres ([#585](https://github.com/kubeet-labs/ambitwin-backend/issues/585)) ([4679060](https://github.com/kubeet-labs/ambitwin-backend/commit/46790606cbd45f347034ce5f1f437b2004544307))
* **telemetry:** store a retried batch once ([#474](https://github.com/kubeet-labs/ambitwin-backend/issues/474)) ([fa01361](https://github.com/kubeet-labs/ambitwin-backend/commit/fa01361f1ca2d88942b44ed1ab6abeb108708cce))


### Performance Improvements

* **ci:** faster and smaller CI pipeline ([#586](https://github.com/kubeet-labs/ambitwin-backend/issues/586)) ([675f74c](https://github.com/kubeet-labs/ambitwin-backend/commit/675f74cdabb79210c48ca570f9eec4e869c55432))

## [0.3.0](https://github.com/kubeet-labs/ambitwin-backend/compare/telemetry-v0.2.0...telemetry-v0.3.0) (2026-12-20)


### Features

* **dashboard:** let editors choose a building's cards ([#542](https://github.com/kubeet-labs/ambitwin-backend/issues/542)) ([e35402e](https://github.com/kubeet-labs/ambitwin-backend/commit/e35402ea42927c15524d4a6d9c81f07100dfae0a))
* device UI dashboard tracking ([#465](https://github.com/kubeet-labs/ambitwin-backend/issues/465)) ([acdf9d3](https://github.com/kubeet-labs/ambitwin-backend/commit/acdf9d39cdcb1fadc99aa99d35c27e5279ca8203))
* floor plans building creation ([#390](https://github.com/kubeet-labs/ambitwin-backend/issues/390)) ([7166581](https://github.com/kubeet-labs/ambitwin-backend/commit/716658189acfc78975d7e8f6243edc9311b7f0c7))
* frontend restyling + sensors ([#429](https://github.com/kubeet-labs/ambitwin-backend/issues/429)) ([69330ce](https://github.com/kubeet-labs/ambitwin-backend/commit/69330cebc6ed857c5ec570ead7ba217d2c2c0352))
* **infra:** dev suite infrastructure improvement  ([#420](https://github.com/kubeet-labs/ambitwin-backend/issues/420)) ([428b0e0](https://github.com/kubeet-labs/ambitwin-backend/commit/428b0e0d3acc1d69f4df3c4a54b2221062756a90))
* live WiFi device positions in the dashboard ([#494](https://github.com/kubeet-labs/ambitwin-backend/issues/494)) ([ef0f775](https://github.com/kubeet-labs/ambitwin-backend/commit/ef0f7754cd7951c5df19d9656ed669d2a9ef6918))
* router simulator ([#440](https://github.com/kubeet-labs/ambitwin-backend/issues/440)) ([877bfe0](https://github.com/kubeet-labs/ambitwin-backend/commit/877bfe04a6581d29048ab02c812f2ae4fd375e7b))
* **telemetry:** one value per reading, min/max limits ([#526](https://github.com/kubeet-labs/ambitwin-backend/issues/526)) ([a0f9dec](https://github.com/kubeet-labs/ambitwin-backend/commit/a0f9dec9331c21be1da090f800e46a59afeacc23))
* wireless device counting ([#402](https://github.com/kubeet-labs/ambitwin-backend/issues/402)) ([235d836](https://github.com/kubeet-labs/ambitwin-backend/commit/235d83648419575129507fe13e4b2e61b76ff92b))


### Bug Fixes

* alert preferences ([#415](https://github.com/kubeet-labs/ambitwin-backend/issues/415)) ([f0bcec9](https://github.com/kubeet-labs/ambitwin-backend/commit/f0bcec9d69079613b63b8f94732bc7626a2e60c1))
* **ci:** tear down integration stacks when tests fail ([#466](https://github.com/kubeet-labs/ambitwin-backend/issues/466)) ([83f4264](https://github.com/kubeet-labs/ambitwin-backend/commit/83f42645547ba901109d11077e8c17025cb28878))
* commit registration offsets only after the work is done ([#478](https://github.com/kubeet-labs/ambitwin-backend/issues/478)) ([2328cce](https://github.com/kubeet-labs/ambitwin-backend/commit/2328cce6ede26c65de83b6a827e8e205a5d5375e))
* commons and project structure ([#383](https://github.com/kubeet-labs/ambitwin-backend/issues/383)) ([05b9fc1](https://github.com/kubeet-labs/ambitwin-backend/commit/05b9fc1ae0e51f0f05438aff17e73756a84ff7fb))
* **deps:** bump serde_json for RUSTSEC-2026-0649 ([#573](https://github.com/kubeet-labs/ambitwin-backend/issues/573)) ([fe66395](https://github.com/kubeet-labs/ambitwin-backend/commit/fe66395edd76e1fe6db8b7494806755ff43dff85))
* **deps:** bump url past RUSTSEC-2026-0592 ([#529](https://github.com/kubeet-labs/ambitwin-backend/issues/529)) ([6fb02dd](https://github.com/kubeet-labs/ambitwin-backend/commit/6fb02dd349a977671b152e25d49d0c20d271a1b4))
* **deps:** update telemetry ([#536](https://github.com/kubeet-labs/ambitwin-backend/issues/536)) ([3ce0038](https://github.com/kubeet-labs/ambitwin-backend/commit/3ce00380bf4184cb33a6e273ec70ddc630773058))
* harden internal auth in the shared libs ([#568](https://github.com/kubeet-labs/ambitwin-backend/issues/568)) ([d55850f](https://github.com/kubeet-labs/ambitwin-backend/commit/d55850fdb4ffed216fe65b06bb7df79874369f11))
* key rate limits on the edge's address, drop idle clients ([#472](https://github.com/kubeet-labs/ambitwin-backend/issues/472)) ([b894459](https://github.com/kubeet-labs/ambitwin-backend/commit/b8944590b5c60a5599a7713382dc6e6f3aa47a69))
* make the telemetry and registry dev healthchecks pass ([#432](https://github.com/kubeet-labs/ambitwin-backend/issues/432)) ([970283b](https://github.com/kubeet-labs/ambitwin-backend/commit/970283bfd49fd555566c7b8124a16f241fcc2684))
* metrics catalog ([#422](https://github.com/kubeet-labs/ambitwin-backend/issues/422)) ([a5cab7e](https://github.com/kubeet-labs/ambitwin-backend/commit/a5cab7ec455a5919308b1d98b598be5ef1a2e0b5))
* sensor to simulator entanglement ([#431](https://github.com/kubeet-labs/ambitwin-backend/issues/431)) ([a59814c](https://github.com/kubeet-labs/ambitwin-backend/commit/a59814c92195d0528259d123909aaf9e47e33209))
* standardize schemas across the repo ([#408](https://github.com/kubeet-labs/ambitwin-backend/issues/408)) ([112a7cf](https://github.com/kubeet-labs/ambitwin-backend/commit/112a7cfbe7710fb300c01e3059ae4f81a5a8fd9f))
* **telemetry:** never silently drop alerts after a bad start ([#470](https://github.com/kubeet-labs/ambitwin-backend/issues/470)) ([219b81a](https://github.com/kubeet-labs/ambitwin-backend/commit/219b81a21ba4a81ba480c0339c6b437ede325a57))
* **telemetry:** stop timescale jobs in test postgres ([#585](https://github.com/kubeet-labs/ambitwin-backend/issues/585)) ([4679060](https://github.com/kubeet-labs/ambitwin-backend/commit/46790606cbd45f347034ce5f1f437b2004544307))
* **telemetry:** store a retried batch once ([#474](https://github.com/kubeet-labs/ambitwin-backend/issues/474)) ([fa01361](https://github.com/kubeet-labs/ambitwin-backend/commit/fa01361f1ca2d88942b44ed1ab6abeb108708cce))


### Performance Improvements

* **ci:** faster and smaller CI pipeline ([#586](https://github.com/kubeet-labs/ambitwin-backend/issues/586)) ([675f74c](https://github.com/kubeet-labs/ambitwin-backend/commit/675f74cdabb79210c48ca570f9eec4e869c55432))

## [0.2.0](https://github.com/kubeet-labs/ambitwin-backend/compare/telemetry-v0.1.0...telemetry-v0.2.0) (2026-12-19)


### Features

* **dashboard:** let editors choose a building's cards ([#542](https://github.com/kubeet-labs/ambitwin-backend/issues/542)) ([e35402e](https://github.com/kubeet-labs/ambitwin-backend/commit/e35402ea42927c15524d4a6d9c81f07100dfae0a))
* device UI dashboard tracking ([#465](https://github.com/kubeet-labs/ambitwin-backend/issues/465)) ([acdf9d3](https://github.com/kubeet-labs/ambitwin-backend/commit/acdf9d39cdcb1fadc99aa99d35c27e5279ca8203))
* floor plans building creation ([#390](https://github.com/kubeet-labs/ambitwin-backend/issues/390)) ([7166581](https://github.com/kubeet-labs/ambitwin-backend/commit/716658189acfc78975d7e8f6243edc9311b7f0c7))
* frontend restyling + sensors ([#429](https://github.com/kubeet-labs/ambitwin-backend/issues/429)) ([69330ce](https://github.com/kubeet-labs/ambitwin-backend/commit/69330cebc6ed857c5ec570ead7ba217d2c2c0352))
* **infra:** dev suite infrastructure improvement  ([#420](https://github.com/kubeet-labs/ambitwin-backend/issues/420)) ([428b0e0](https://github.com/kubeet-labs/ambitwin-backend/commit/428b0e0d3acc1d69f4df3c4a54b2221062756a90))
* live WiFi device positions in the dashboard ([#494](https://github.com/kubeet-labs/ambitwin-backend/issues/494)) ([ef0f775](https://github.com/kubeet-labs/ambitwin-backend/commit/ef0f7754cd7951c5df19d9656ed669d2a9ef6918))
* router simulator ([#440](https://github.com/kubeet-labs/ambitwin-backend/issues/440)) ([877bfe0](https://github.com/kubeet-labs/ambitwin-backend/commit/877bfe04a6581d29048ab02c812f2ae4fd375e7b))
* **telemetry:** one value per reading, min/max limits ([#526](https://github.com/kubeet-labs/ambitwin-backend/issues/526)) ([a0f9dec](https://github.com/kubeet-labs/ambitwin-backend/commit/a0f9dec9331c21be1da090f800e46a59afeacc23))
* wireless device counting ([#402](https://github.com/kubeet-labs/ambitwin-backend/issues/402)) ([235d836](https://github.com/kubeet-labs/ambitwin-backend/commit/235d83648419575129507fe13e4b2e61b76ff92b))


### Bug Fixes

* alert preferences ([#415](https://github.com/kubeet-labs/ambitwin-backend/issues/415)) ([f0bcec9](https://github.com/kubeet-labs/ambitwin-backend/commit/f0bcec9d69079613b63b8f94732bc7626a2e60c1))
* **ci:** tear down integration stacks when tests fail ([#466](https://github.com/kubeet-labs/ambitwin-backend/issues/466)) ([83f4264](https://github.com/kubeet-labs/ambitwin-backend/commit/83f42645547ba901109d11077e8c17025cb28878))
* commit registration offsets only after the work is done ([#478](https://github.com/kubeet-labs/ambitwin-backend/issues/478)) ([2328cce](https://github.com/kubeet-labs/ambitwin-backend/commit/2328cce6ede26c65de83b6a827e8e205a5d5375e))
* commons and project structure ([#383](https://github.com/kubeet-labs/ambitwin-backend/issues/383)) ([05b9fc1](https://github.com/kubeet-labs/ambitwin-backend/commit/05b9fc1ae0e51f0f05438aff17e73756a84ff7fb))
* **deps:** bump serde_json for RUSTSEC-2026-0649 ([#573](https://github.com/kubeet-labs/ambitwin-backend/issues/573)) ([fe66395](https://github.com/kubeet-labs/ambitwin-backend/commit/fe66395edd76e1fe6db8b7494806755ff43dff85))
* **deps:** bump url past RUSTSEC-2026-0592 ([#529](https://github.com/kubeet-labs/ambitwin-backend/issues/529)) ([6fb02dd](https://github.com/kubeet-labs/ambitwin-backend/commit/6fb02dd349a977671b152e25d49d0c20d271a1b4))
* **deps:** update telemetry ([#536](https://github.com/kubeet-labs/ambitwin-backend/issues/536)) ([3ce0038](https://github.com/kubeet-labs/ambitwin-backend/commit/3ce00380bf4184cb33a6e273ec70ddc630773058))
* harden internal auth in the shared libs ([#568](https://github.com/kubeet-labs/ambitwin-backend/issues/568)) ([d55850f](https://github.com/kubeet-labs/ambitwin-backend/commit/d55850fdb4ffed216fe65b06bb7df79874369f11))
* key rate limits on the edge's address, drop idle clients ([#472](https://github.com/kubeet-labs/ambitwin-backend/issues/472)) ([b894459](https://github.com/kubeet-labs/ambitwin-backend/commit/b8944590b5c60a5599a7713382dc6e6f3aa47a69))
* make the telemetry and registry dev healthchecks pass ([#432](https://github.com/kubeet-labs/ambitwin-backend/issues/432)) ([970283b](https://github.com/kubeet-labs/ambitwin-backend/commit/970283bfd49fd555566c7b8124a16f241fcc2684))
* metrics catalog ([#422](https://github.com/kubeet-labs/ambitwin-backend/issues/422)) ([a5cab7e](https://github.com/kubeet-labs/ambitwin-backend/commit/a5cab7ec455a5919308b1d98b598be5ef1a2e0b5))
* sensor to simulator entanglement ([#431](https://github.com/kubeet-labs/ambitwin-backend/issues/431)) ([a59814c](https://github.com/kubeet-labs/ambitwin-backend/commit/a59814c92195d0528259d123909aaf9e47e33209))
* standardize schemas across the repo ([#408](https://github.com/kubeet-labs/ambitwin-backend/issues/408)) ([112a7cf](https://github.com/kubeet-labs/ambitwin-backend/commit/112a7cfbe7710fb300c01e3059ae4f81a5a8fd9f))
* **telemetry:** never silently drop alerts after a bad start ([#470](https://github.com/kubeet-labs/ambitwin-backend/issues/470)) ([219b81a](https://github.com/kubeet-labs/ambitwin-backend/commit/219b81a21ba4a81ba480c0339c6b437ede325a57))
* **telemetry:** stop timescale jobs in test postgres ([#585](https://github.com/kubeet-labs/ambitwin-backend/issues/585)) ([4679060](https://github.com/kubeet-labs/ambitwin-backend/commit/46790606cbd45f347034ce5f1f437b2004544307))
* **telemetry:** store a retried batch once ([#474](https://github.com/kubeet-labs/ambitwin-backend/issues/474)) ([fa01361](https://github.com/kubeet-labs/ambitwin-backend/commit/fa01361f1ca2d88942b44ed1ab6abeb108708cce))


### Performance Improvements

* **ci:** faster and smaller CI pipeline ([#586](https://github.com/kubeet-labs/ambitwin-backend/issues/586)) ([675f74c](https://github.com/kubeet-labs/ambitwin-backend/commit/675f74cdabb79210c48ca570f9eec4e869c55432))
