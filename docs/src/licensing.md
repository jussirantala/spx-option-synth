# Licensing

Copyright (C) 2026 Jussi Rantala.

`spx-option-synth` is dual-licensed:

- **GNU Affero General Public License v3.0 only (AGPL-3.0-only)** for everyone. The full text is the
  [`LICENSE`](https://github.com/jussirantala/spx-option-synth/blob/main/LICENSE) file in the
  repository and in every release archive.
- **A commercial licence** from the author, for use without the AGPL obligations — for example
  running a modified version as a closed service. To ask for one, contact the author via
  <https://github.com/jussirantala>.

The licence covers the software only. It says nothing about the market data you load into it; see
[Free data sources](./data-sources.md) for that.

## AGPL section 13: running a modified version as a service

If you modify the server and let other people interact with it over a network, AGPL-3.0 section 13
requires you to offer those users the source of your modified version. The server helps with this:
it returns `source_url` in the `/v1/data` response and shows it in the OpenAPI description.

The default is `https://github.com/jussirantala/spx-option-synth`. **If you run a modified version
as a network service, set `api.source_url` to where your users can get your modified source:**

```toml
[api]
source_url = "https://example.com/your-fork-of-spx-option-synth"
```

Running an unmodified version needs no change. This page is a practical note, not legal advice; read
the licence text.

## Contributions

Contributions are made under the [Contributor License Agreement](https://github.com/jussirantala/spx-option-synth/blob/main/CLA.md),
adapted from the Apache Individual CLA v2.2. It exists so the project can be offered under the
commercial licence as well as the AGPL. You keep the copyright in your contribution and accept the
agreement by ticking the checkbox in the pull request template.
