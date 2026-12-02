# Teleplot dashboards (YAML)

Teleplot serves every dashboard file in its dashboards directory and reloads
it when a file changes:

- **Kibana exports (`.ndjson`).** Supported panels render as they do in Kibana; anything else shows as a labelled card. Run `teleplot check` to see which is which.
- **Teleplot YAML (`.yaml`).** Covered below. `teleplot convert export.ndjson --out dashboards/` turns a Kibana export into YAML to start from.

[`dashboards/delivery-overview.yaml`](../dashboards/delivery-overview.yaml) is
a complete example and uses every feature described here.

## Shape

```yaml
id: delivery-overview            # used in the URL: /d/delivery-overview
title: Delivery Overview
time: { from: now-90d/d, to: now }   # default range; Kibana date math
min_samples: 5                   # flag buckets with fewer documents
query: { language: kql, text: "" }   # applies to every panel (optional)
controls:                        # viewer-selectable filters, shown as dropdowns
  - { id: team, title: Team, field: team, data_view: { index: delivery-prs, time_field: merged_at } }
annotations: [...]               # events marked on every time-series chart (below)
panels:
  - id: lead-time
    title: Change lead time
    description: Median hours from commit to production.   # optional; shown as ⓘ by the title
    grid: { x: 0, y: 0, w: 12, h: 7 }   # Kibana's 48-column grid, 20px rows
    content: { type: chart, kind: metric, layers: [...] }
```

A panel's `description` says what it measures and how to read it: the
definition behind a number, its unit, what counts. It shows as an ⓘ beside
the title, and hovering or focusing it reveals the text. Kibana panel
descriptions convert as Kibana shows them: the dashboard's panel setting, or
else a library visualization's own description. Descriptions don't appear in printed PDFs.

Panel `content` is one of:

- `type: chart`, which has a `kind` (`xy`, `metric`, `pie`, `donut`, `treemap`, `waffle`, `table`, `heatmap`, `gauge`, `calendar`, `timeline`, `box_plot` or `state_timeline`), an optional `query` and `filters`, `layers`, and `annotations` of its own. Charts converted from Kibana can also carry `warnings`, naming parts of the original that Teleplot does not draw (a Lens annotation group linked from the library, for example). The panel shows them.
- `type: markdown` with `text`.

## Layers and columns

A layer queries one data view. Its columns are either:

- **Buckets:** `date_histogram`, `terms`, `filters`, `histogram`, `ranges`, `log_histogram`;
- **Per row** (document and ES|QL layers): `value`;
- **Metrics:** `count`, `sum`, `average`, `min`, `max`, `median`, `percentile`, `unique_count`, `last_value`, `standard_deviation`, `static_value`, `time_range`;
- **Computed from other columns:** `formula`, `moving_average`, `cumulative_sum`, `differences`, `counter_rate`, `overall`, `rolling_median`;
- **Shared:** `metric`, a metric defined once by name (see [Shared metrics](#shared-metrics)).

Buckets nest in the order listed. Any column can also have:

| Key | Meaning |
|---|---|
| `label` | Shown in legends, tables and tiles |
| `format` | `{ kind: number \| percent \| bytes \| duration \| currency, decimals, suffix, compact }` |
| `filter` | `{ language: kql, text: ... }`, restricting just this column |
| `time_shift` | `previous` (the range before this one) or a duration such as `1w` |
| `per` | `second`, `minute`, `hour`, `day` or `week`: a rate, with each value divided by the length of its date-histogram bucket, or by the whole range when there is no date histogram. Partial buckets at the range's edges count only the part inside the range. Shown with a suffix such as `/d`, as Kibana's "normalize by unit". Metric and computed columns only |
| `helper: true` | An input to another column, not drawn |
| `thresholds` | Benchmark bands, below |

The `encoding` (`as:`) says how columns are drawn:

| `as` | Fields |
|---|---|
| `xy` | `series` (line, area, bar, …, `bar_percentage_stacked`), `x`, `y: [...]`, `split`; and `interpolation`, `missing`, `legend_stats`, `facet` (below) |
| `metric` | `value`, `secondary`, `breakdown`, `max`, `progress`, `badge` (below) |
| `pie` | `groups`, `values`: for `pie`, `donut`, `treemap` (up to two levels of groups) and `waffle` charts |
| `gauge` | `value`, `min`, `max`, `goal`, `shape` (`arc`, `semi_circle`, `circle`, `horizontal_bullet`, `vertical_bullet`), `bands` (below) |
| `calendar` | `date` (a 1-day date histogram), `value`: one square a day, in weeks |
| `table` | `columns`, `styles`, `sparkline` (below) |
| `sparkline` | `x` (a date histogram), `y`, `by`: a small line drawn inside the chart's metric tiles or table rows |
| `band` | `x`, `low`, `mid`, `high`: a line inside a shaded band, e.g. median within p25–p75 |
| `scatter` | `x`, `y`, `split`, `trend`, `log_scale`, `percentiles`: needs a document layer |
| `heatmap` | `x`, `y`, `value`: cells coloured by `value` (for `kind: heatmap`) |
| `timeline` | `trace`, `span`, `parent`, `start`, `end`, `label`, `color`: spans as nested bars (for `kind: timeline`) |
| `box` | `group` (a terms column), `q1`, `median`, `q3`, `low`, `high`, `count`, `log_scale`: one box per group (for `kind: box_plot`) |
| `swarm` | `group`, `value`, `color`, `log_scale`, `series_styles`: one dot per document, dodged (for `kind: box_plot`) |
| `states` | `row`, `start`, `end`, `state`, `text`, `series_styles`: one bar per document (for `kind: state_timeline`) |
| `reference_lines` | `lines`: lines at fixed values across the chart's other layers (below) |

### Formulas

A formula combines other columns of its layer:

```yaml
- { id: failed, op: count, filter: { language: kql, text: "result : failure" }, helper: true }
- { id: all, op: count, helper: true }
- id: rate
  op: formula
  text: "count(kql='result : failure') / count()"     # shown to people
  expr: { call: divide, args: [failed, all] }         # what is computed
  format: { kind: percent, decimals: 1 }
```

`expr` is a number, a column id, or `{ call, args }`. The available calls are:

- arithmetic: `add`, `subtract`, `multiply`, `divide`
- functions: `abs`, `pow`, `sqrt`, `round`, `floor`, `ceil`, `log`, `exp`, `mod`, `clamp`, `pick_min`, `pick_max`, `defaults`

Division by zero leaves the cell empty.

### Shared metrics

Define a metric once and use it by name, so "change fail rate" is computed
the same way on every panel and every dashboard. Shared metrics live in
`metrics.yaml` in the dashboards directory (dashboards in `agents/` use it
too):

```yaml
# dashboards/metrics.yaml
metrics:
  deployments:
    label: Deployments
    description: Planned production deployments, leaving out rework.
    op: count
    filter: { language: kql, text: "is_rework : false" }
  change_fail_rate:
    label: Change fail rate
    description: Share of planned deployments that failed in production.
    op: formula
    text: "count(kql='result : failure') / count()"
    expr: { call: divide, args: [failed, all] }
    inputs:
      failed: { op: metric, name: deployments, filter: { language: kql, text: "result : failure" } }
      all: { op: metric, name: deployments }
    format: { kind: percent, decimals: 1 }
    thresholds:
      - { label: Elite, to: 0.05 }
      - { label: Low, from: 0.05 }
```

A column then uses one with `op: metric`:

```yaml
columns:
  - { id: rate, op: metric, name: change_fail_rate }
  - { id: rate-prev, label: Previous period, op: metric, name: change_fail_rate, time_shift: previous }
```

- **What a metric is.** A column without an id: a metric operation (`count`,
  `median`, `percentile`, …), a `formula` over named `inputs`, or another
  metric by name, perhaps with a filter (`failed_deployments` above could be
  its own metric). Buckets can't be metrics.
- **Overrides.** The column's own `label`, `format`, `thresholds`, `per` and
  `time_shift` win over the metric's. Its `filter` narrows the metric's: both
  apply. A formula's inputs inherit the column's filter and time shift, so
  `time_shift: previous` shifts the whole calculation.
- **A dashboard's own.** A dashboard can define metrics under `metrics:`.
  One with the same name as a shared metric is used instead, and lint warns,
  since its numbers may then differ from other dashboards'.
- **How it runs.** References are expanded when the dashboard is loaded: a
  formula becomes its formula column plus a helper column per input, with
  ids `<column>__<input>`. The file keeps the reference, and so do panels an
  agent edits through MCP. A reference that can't be expanded makes that
  panel a placeholder that says why; the rest of the dashboard still works.
- **Checking.** `teleplot lint metrics.yaml` checks the definitions;
  `teleplot lint` on a dashboard reports an unknown name at the column that
  uses it, with the names that exist. `teleplot schema --metrics` prints the
  library's JSON Schema. Agents list the metrics with `teleplot_list_metrics`.

### Comparing with the previous period

Give a metric tile a `secondary` column that measures the same thing with
`time_shift: previous`. That can be the same operation, or a formula over
shifted parts. The tile then shows the change as a percentage. When the two
measure different things, the tile shows both values but no percentage.

### Benchmark bands

```yaml
thresholds:
  - { label: Elite, to: 24 }              # from inclusive, to exclusive
  - { label: High, from: 24, to: 168 }
  - { label: Low, from: 168, color: "#F2495C" }
```

Where the bands appear:

- **Metric tiles:** a badge naming the band the value falls in.
- **Tables:** a coloured dot beside the value.
- **Line, band and scatter charts:** shading behind the data.

Default colours run green → blue → orange → red. Choose bands deliberately.
DORA's 2025 report no longer publishes elite/high/medium/low levels, and
whether a lower or a higher value is better depends on the metric.

### Reference lines

A layer encoded as `reference_lines` draws a line across an `xy` chart for
each of its columns: a target, or a value computed over the whole range,
such as a percentile. Its columns must not be buckets, so each has one value.

```yaml
- id: sle
  data_view: { index: delivery-prs, time_field: merged_at }
  columns:
    - { id: target, label: Target, op: static_value, value: 24 }
    - { id: p85, label: 85% of PRs within, op: percentile, field: cycle_time_hours, percent: 85 }
  encoding:
    as: reference_lines
    lines:
      - { column: target, color: "#73BF69", fill: below }
      - { column: p85, style: dashed }
```

Each line can set:

- `axis`: `left` (the default) or `right` for a horizontal line, `bottom` for a vertical line at an x value;
- `color`;
- `style`: `solid`, `dashed` or `dotted`;
- `fill`: `above` or `below` to shade one side;
- `show_label: false` to hide its label and value.

The value axis stretches so every line is visible. Kibana's Lens
reference-line layers convert to this.

### Distributions: log histograms, percentiles and heatmaps

Durations such as cycle time have long tails, so a few slow PRs squash an
evenly bucketed histogram. A `log_histogram` buckets them on a log scale:

```yaml
- { id: hours, op: log_histogram, field: cycle_time_hours, min: 2, max: 2000, format: { kind: number, suffix: " h" } }
```

- `per_decade` sets how many buckets per factor of ten. With 1, 2 or 3 the bounds are round: 1, 3, or 1, 2, 5 (the default is 3). With more, they are evenly spaced.
- The first and last buckets are open. Values below `min` count in the first, and values above `max` count in the last, so no document is left out.
- The search is a `range` aggregation, so no scripts are involved.
- On an `xy` chart, the buckets are drawn as bins on a log x axis. A `reference_lines` layer with `axis: bottom` and `percentile` columns marks service-level expectations, for example "85% of PRs merge within 254 h".

A scatter's `percentiles: [50, 85, 95]` draws dashed lines at those
percentiles of the points shown. They are computed in the browser, by
nearest rank: the smallest value with at least that share of points at or
below it. So they cover the document layer's `limit`, not every document.
Use a `reference_lines` layer of `percentile` columns to cover every
document; Elasticsearch computes those approximately.

A `heatmap` chart colours one cell per pair of buckets:

```yaml
kind: heatmap
layers:
  - id: prs
    data_view: { index: delivery-prs, time_field: merged_at }
    columns:
      - { id: week, op: date_histogram, field: merged_at, interval: 1w }
      - { id: hours, op: log_histogram, field: cycle_time_hours, min: 2, max: 2000 }
      - { id: n, label: Merged PRs, op: count }
    encoding: { as: heatmap, x: week, y: hours, value: n }
```

- `x` and `y` are bucket columns, and `y` is optional.
- Numeric rows run upwards in value order, and log-histogram rows are labelled as ranges. Other rows keep their table order from the top down, as in Kibana.
- Colours run from light (smallest) to dark (largest) on one hue, with a key beside the chart. In the dark theme, small values are dark instead.
- Kibana's Lens heatmaps convert to this. Their colour palette is not carried over, because it changes only the colours.

### Annotations

Annotations mark events on time-series charts. A failed deployment, an
incident or a release freeze then sits on the same axis as the metric it
might explain. Dashboard `annotations` are marked on every chart with a time
x axis: line, bar and area charts over a date histogram, bands, scatters
over the data view's time field, and heatmaps. A chart can also have
`annotations` of its own.

```yaml
annotations:
  - id: failed-deploys
    label: Failed deployments
    data_view: { index: delivery-deployments, time_field: deployed_at }
    query: { language: kql, text: "result : failure" }
    text: team                     # shown on hover
    color: "#F2495C"
  - id: incidents
    label: Major incidents
    data_view: { index: delivery-incidents, time_field: created_at }
    query: { language: kql, text: "severity : (sev1 or sev2)" }
    end: resolved_at               # a range: shaded from created to resolved
  - id: freeze
    label: Release freeze
    events:
      - { at: "2026-07-01T00:00:00Z", to: "2026-07-08T00:00:00Z", text: Q3 freeze }
```

- **Two kinds.** An annotation either searches a `data_view` (optionally narrowed by `query`), or lists fixed `events` with ISO 8601 times.
- **Fields.** `time` is the field holding each event's time; it defaults to the data view's time field. `end` turns events into ranges. `limit` caps the events at the most recent ones (500 by default).
- **Filters.** The dashboard's query, filter pills and control selections apply to annotation searches too, so choosing a team shows that team's events. A control on a field the annotated documents don't have is skipped. Set `ignore_global_filters: true` to mark every event, which is what Kibana does by default.
- **Drawing.** Each event is a thin line with a tick at the foot of the chart, and ranges are shaded. `color` and `style` (`solid`, `dashed`, `dotted`) set how. The legend names each annotation; hovering near an event shows its date and `text`.
- **Searches.** Each annotation is one search, sent once per dashboard however many charts show it. **Inspect** lists it with the panel's other searches.
- **Kibana.** Lens annotation layers saved with the visualization convert, both query and manual annotations. Annotation groups linked from Kibana's library are reported as a warning.

### Document layers

```yaml
documents: { limit: 3000, sort: merged_at }   # newest 3,000, drawn oldest first
columns:
  - { id: merged, op: value, field: merged_at }
  - { id: hours, op: value, field: cycle_time_hours }
  - { id: trend, op: rolling_median, of: hours, window: 50 }
```

A document layer draws one row per document. Only `value` columns and
computed columns are allowed in it.

### ES|QL layers

A layer with an `esql` query runs it with `POST /_query` instead of
building a search. Each result row is a row of the layer, and its columns
are `value` columns that name result columns:

```yaml
- id: ai
  data_view: { index: delivery-prs, time_field: merged_at }
  esql:
    query: |
      FROM delivery-prs
      | STATS ai = MEDIAN(CASE(ai_assisted, cycle_time_hours)),
              other = MEDIAN(CASE(NOT ai_assisted, cycle_time_hours)) BY team
      | EVAL change = ai / other - 1
  columns:
    - { id: team, op: value, field: team }
    - { id: change, label: Change, op: value, field: change, format: { kind: percent } }
  encoding: { as: table, columns: [team, change] }
```

- **Filters.** As in Kibana, the dashboard's time range (on the data view's `time_field`), its query, the filter pills and the control selections narrow the documents the query reads. They are sent as `_query`'s `filter`, so the query itself needs no `WHERE` for them.
- **Time range.** `?_tstart` and `?_tend` in the query are the range's start and end. Kibana's ES|QL control variables (`?team`, set from a dropdown) are not supported: lint reports them, and Kibana panels that use them become placeholders.
- **Columns.** Aggregate in the query, not with column operations. Computed columns (formulas, moving averages and the rest) work over the rows.
- **Types.** Date columns (for example from `BUCKET(merged_at, 1 week)`) are drawn on a time axis; numbers on a numeric axis.
- **Kibana.** Lens ES|QL panels (`textBased`) convert, with their data view's time field and column formats.

### insight layers

A layer with an `insight` block asks an [insight](https://github.com/grahambrooks/insight)
server's series API (`POST /api/series`) instead of Elasticsearch, so a dashboard can chart
data that insight collects. The data view's `index` names the record type, and its
`time_field` names the record's time field. The dashboard's time range is sent with the
request. The server is set in `teleplot.yaml`:

```yaml
insight:
  url: http://127.0.0.1:3000
```

With `insight:` set, `elasticsearch:` may be left out. The config then charts insight
series only: each Elasticsearch or ES|QL panel fails on its own with "no Elasticsearch
configured". habit embeds Teleplot this way.

A program can also embed Teleplot itself, through `teleplot::server::serve_on`. Its
browser client is WASM, which cargo doesn't build for a dependency. Build it with
`cargo leptos build --release --frontend-only --precompress` from a checkout of the same
revision, then point the dependent build at it with `TELEPLOT_SITE_DIR=<checkout>/target/site`.

```yaml
- id: teams
  data_view: { index: duplication_repo, time_field: changed_at }
  insight:
    interval: 1w                         # <n>h, <n>d, 1w or 1M (UTC); omit for the whole range
    latest_by: repo                      # carry each repo's latest value into later weeks
    group_by: [{ field: team, size: 10 }]
    filters: [{ field: removed, op: eq, value: false }]   # eq, in, not_in, exists, range
    columns:                             # count, sum, avg, min, max, median, percentile (p: 0-100), unique_count, last_value
      - { id: dup, op: sum, field: duplicate_lines }
      - { id: sig, op: sum, field: significant_lines }
  columns:
    - { id: week, op: value, field: t }  # the bucket start, when there is an interval
    - { id: team, op: value, field: team }
    - { id: dup, op: value, field: dup, helper: true }
    - { id: sig, op: value, field: sig, helper: true }
    - { id: ratio, op: formula, expr: { call: divide, args: [dup, sig] }, format: { kind: percent } }
  encoding: { as: xy, series: line, x: week, y: [ratio], split: team }
```

- **Columns.** Aggregate in `insight.columns`. The layer's own columns are `value` columns naming result columns (`t`, the `group_by` fields and the `insight.columns` ids), plus computed columns such as formulas.
- **`latest_by`.** For records written only when a value changes, such as mimeo's duplication records: each bucket aggregates the latest record per key at or before its end.
- **Filters.** The dashboard's query, filter pills and controls are Elasticsearch queries and don't apply to insight layers. Filter in `insight.filters`.
- **Ranking and folding groups.** `group_by: [{ field: language, size: 12, order_by: code }]` keeps the 12 groups with the largest `code` column, largest first; without `order_by`, `size` keeps the groups with the most records and rows come in key order. `rest: Other types` folds the groups past `size` into one, instead of leaving them out, so shares still add up.
- **Whole axes.** With an `interval`, insight returns every bucket start in the range, and the chart's time axis spans them all: a few weeks with data keep weekly bars, not bars as wide as the gaps between them. Grouping by `hour` or `weekday` (alone or together) returns every hour or weekday, counting 0 for the empty ones.
- **Calendars and heatmaps** take an insight layer's `value` columns as their buckets: `interval: 1d` with `{ id: day, op: value, field: t }` for a calendar, and two `group_by` fields for a heatmap.
- **No query bar.** A dashboard whose charts are all insight layers hides the query bar and filter pills, which would filter nothing.
- **No Elasticsearch needed.** A dashboard whose layers are all insight layers sends nothing to Elasticsearch. `teleplot.yaml` still needs an `elasticsearch` section.
- **Inspect** shows the series request and insight's response, including the query insight ran.
- Complete examples are the software-analytics package's dashboards (its `dashboards/` directory), e.g. `duplication.yaml` over mimeo's duplication records.

### insight records

With `select` instead of `columns`, an insight layer asks for records, one
row per record, rather than a series. habit's series API supports this; it
is an extension of the contract, which insight itself doesn't have.

```yaml
- id: spans
  data_view: { index: span, time_field: observed_at }
  insight:
    filters: [{ field: trace_id, op: exists }]
    select: [trace_id, span_id, parent_span_id, observed_at, end_at, label, span_type]
    complete: trace_id   # whole traces only: never split one across the limit
    limit: 5000          # rows; newest first
  columns:
    - { id: trace, op: value, field: trace_id }
    ...
```

- Rows come newest first, so `limit` keeps the most recent.
- `complete` takes rows in whole groups of a field.
- `select` can't be combined with `columns`, `group_by`, `interval` or `latest_by`.

### Small samples and drill-down

With `min_samples` set:

- **Metric tiles** show their sample size (n), and dim the value when it is below the minimum.
- **Charts** shade the buckets that fall below it.
- **Tables** dim those rows.

Clicking a value of a field that has a control (a table row, a bar, a pie
slice) selects it in that control. This is how drill-down works: from org to
team to repo, using `group`, `team` and `repo` controls.

### Metric tiles: trend, progress and badge

A metric tile can show three more things, as Kibana 9.x's metric chart does:

```yaml
layers:
  - id: lead
    columns:
      - { id: median, op: median, field: change_lead_time_hours }
      - { id: median-prev, op: median, field: change_lead_time_hours, time_shift: previous }
      - { id: target, op: static_value, value: 24 }
    encoding:
      as: metric
      value: median
      secondary: median-prev
      max: target
      progress: true              # a bar of the value against max
      badge: { better: down }     # the secondary as a trend badge
  - id: weekly                    # the background trend line
    columns:
      - { id: week, op: date_histogram, field: deployed_at, interval: 1w }
      - { id: median, op: median, field: change_lead_time_hours }
    encoding: { as: sparkline, x: week, y: median }
```

- **Background trend:** a `sparkline` layer in the same chart, drawn behind the tile. With a `breakdown`, give the sparkline the same column as `by` and each tile gets its own line.
- **Progress bar:** `progress: true` draws the value as a share of `max`.
- **Trend badge.** The badge compares the secondary value with the primary (or with a fixed `baseline`).
  - **Against the primary:** it shows the difference, primary − secondary, signed. This suits "this period against the last".
  - **Against a baseline:** it shows the secondary value itself.
  - **Arrow and colour:** an arrow gives the direction. `better` says which direction is good: `up`, `down` (lead time, failure rates) or `neither`. Good is green and bad is red.
  - **Contents:** `show` chooses `icon`, `value` or `both`.
  - Without a badge, a time-shifted secondary shows its percentage change.
- **Kibana:** Lens trend lines (`trendlineLayerId`), `showBar` and 9.x's `secondaryTrend` convert. The `compare_to` palette means up is good; `temperature` means up is bad; `reversed` swaps them.

### Tables: colour by value, summary row and sparklines

```yaml
encoding:
  as: table
  columns: [team, n, lead]
  styles:
    - { column: n, summary: sum, summary_label: Total }
    - column: lead
      summary: avg
      color:
        mode: cell                # or text, or badge
        stops:                    # each colour from its value up to the next
          - { from: 0, color: "#73BF69" }
          - { from: 24, color: "#5794F2" }
          - { from: 168, color: "#FF9830" }
  sparkline: { layer: weekly, label: Deployments per week }
```

- **Colour by value:** `percent: true` makes the stops percentages of the column's range. `extend_below` colours values under the first stop, and `extend_above: false` with `to` stops colouring past an end.
- **Summary row:** `sum`, `avg`, `count`, `min` or `max` of the column's non-empty values, as Kibana computes it (a count is left unformatted).
- **Sparkline column:** a last column of small lines, from a `sparkline` layer whose `by` matches the table's first column (for example each team's deployments per week). Kibana's datatable has no sparklines; Grafana's has.
- **Kibana:** Lens datatable columns' `colorMode` with a custom palette, and `summaryRow` with `summaryLabel`, convert.

### Lines, gaps, legend statistics and small multiples

```yaml
encoding:
  as: xy
  series: line
  x: week
  y: [median]
  interpolation: smooth           # linear (default), smooth or step
  missing: gap                    # connect (default), gap, zero, carry, lookahead
  legend_stats: [average, last]   # beside each series in the legend
  facet: team                     # one small chart per team, same y scale
```

- **`missing`** decides what an empty bucket does to a line or area: draw across it, leave a gap, or fill it with zero, the previous value (`carry`) or the next (`lookahead`). Bars are never filled. Lens's `fittingFunction` converts, and a Lens chart without one leaves gaps, as Kibana does.
- **`legend_stats`**: `average`, `median`, `min`, `max`, `range`, `first`, `last`, `total`, `count`, `difference`, `difference_percent` or `std_deviation`, over the series' non-empty values. They are added to the series' legend label, so they also appear in PNG exports. Lens 9.4+ `legendStats` convert.
- **`facet`** names a terms column. The panel draws one chart per value, in a grid, all on the same y range, so the charts compare at a glance. With one series, each chart's title carries its legend statistics. Dashboard annotations aren't drawn on facets, because they aren't split by facet.

### Series colours and labels

Colour does one job per chart. Pick it by what the series are:

```yaml
encoding:
  as: xy
  series: bar_percentage_stacked
  x: week
  y: [n]
  split: result
  colors: stable                  # categorical (default), stable or ordinal
  series_styles:                  # by series name: a split value or a column label
    success: { label: Succeeded, color: good }
    failure: { label: Failed, color: critical }
    cancelled: { label: Cancelled, color: neutral }
```

- **`categorical`** (the default) gives series the palette's slots in order.
  Use it when the series are the subject and only appear together on this chart.
- **`stable`** keeps a series name on the same slot on every chart, e.g. each repository.
  The slot comes from a hash of the name; a clash on one chart moves to the next free slot.
- **`ordinal`** colours ordered classes on one hue, light to dark: size bands, age bands, tiers.
  Series are sorted by name, with leading numbers compared as numbers, so name the classes
  `1 under 100`, `2 100-299`, ….
- **`series_styles`** relabel a series (e.g. `"true"` → `Automation`) and set its colour.
  A colour can be:
  - a hex code;
  - a status: `good`, `warning`, `serious` or `critical`, reserved for state such as a CI
    result or an alert's severity;
  - `neutral`, for context;
  - `accent`, for the one series the chart is about (emphasis).

  Quote `"true"` and `"false"` as keys.

The categorical palette and the ordinal ramp pass the dataviz checks against both themes'
panel surfaces. Those checks cover lightness, chroma, colour-blind separation, normal-vision
separation and contrast. Grafana's classic palette, used before, failed three of them in the
dark theme. Past eight series, colours repeat, so fold the tail or use small multiples
(`facet`) instead.

### Durations and shortened names

insight records durations in seconds. Show them in a reader's unit with a `duration` format:

```yaml
- { id: p50, label: Median, op: value, field: p50, format: { kind: duration, from: seconds, to: auto } }
```

- `from` is the unit the values are in: `seconds`, `minutes`, `hours`, `days` or `weeks`.
- `to` is the unit shown, or `auto` for the largest unit that keeps the value at least 1:
  `45 s`, `1.9 min`, `5.2 h`, `3.5 d`.
- With `from: seconds`, axes tick on round durations (30 s, 5 min, 1 h, 1 d).
- Without `from`, `duration` formats the number as before.

A text column with `shorten: true` drops an `owner/` prefix that every value shares. For
example, `acme/payments` shows as `payments`. Values with different owners are left whole, so
an organization's names lose the organization, but a mix of organizations keeps them.

### Gauges

```yaml
kind: gauge
encoding:
  as: gauge
  value: rate
  max: max          # a column, e.g. a static value; 0 and a round number above the value otherwise
  goal: goal        # marked on the scale
  shape: arc
  bands:            # coloured bands along the scale; the value takes its band's colour
    stops:
      - { from: 0, color: "#73BF69" }
      - { from: 0.05, color: "#5794F2" }
      - { from: 0.15, color: "#F2495C" }
```

The bands use the same stops as a table's colour by value (`percent`,
`extend_below`, `extend_above`, `to`). Lens gauges (`lnsGauge`, every shape)
convert with their palette.

### Timelines

`kind: timeline` draws the spans of a trace as nested bars on a time axis, as
an OpenTelemetry trace view does. It needs one row per span: an insight
`select` layer, documents, or ES|QL.

```yaml
content:
  type: chart
  kind: timeline
  layers:
    - id: spans
      data_view: { index: span, time_field: observed_at }
      insight: { select: [trace_id, span_id, parent_span_id, observed_at, end_at, label, span_type], complete: trace_id, limit: 20000 }
      columns:
        - { id: trace, op: value, field: trace_id }
        - { id: span, op: value, field: span_id }
        - { id: parent, op: value, field: parent_span_id }
        - { id: start, op: value, field: observed_at }
        - { id: end, op: value, field: end_at }
        - { id: label, op: value, field: label }
        - { id: type, op: value, field: span_type }
      encoding: { as: timeline, trace: trace, span: span, parent: parent, start: start, end: end, label: label, color: type }
```

- **Finding a trace.** Filter by name (a trace's or any of its spans'),
  set a minimum length, or click a dot in the scatter plot of every trace's
  length over time. The list shows traces newest first, slowest first, or one
  row per name with counts and typical lengths.
- **Limit.** Spans arrive newest first up to `limit`. When more matched (insight
  reports how many), the panel says which traces were left out. Raise `limit`
  to cover the range; habit allows up to 20,000.
- **Nesting.** A span is drawn under the span whose `span` equals its
  `parent`. Spans whose parent is missing are drawn at the top level.
- **Waterfall or flame graph.** The waterfall has one row per span; traces
  with more than 50 spans open folded to the levels that fit. The flame graph
  stacks spans by depth, with extra lanes for siblings that ran side by side.
- **Scale.** The axis is at least 100 ms long, so short traces look short;
  "Fit trace" stretches one across the width.
- **Highlighting.** Click a span to highlight every span with its name.
- **Critical path.** The chain of spans the trace's end waited on, drawn
  through the bars, with its time by `color` value. Speeding up a span off
  the path wouldn't have shortened the trace.
- **Compare.** Keep one trace as the baseline, then pick another. Both draw
  on one axis, with the span names whose own time changed most.
- **Own time.** Below the bars, each `color` value's own time: its spans'
  durations less the time their children cover. For Claude Code that splits
  an interaction into time in the model, waiting for permission, and running
  tools.

### Box plots and beeswarms

`kind: box_plot` compares distributions side by side, one row per team or
repo, on one value axis. It takes a `box` layer, a `swarm` layer, or both,
and `reference_lines` drawn across the value axis.

```yaml
content:
  type: chart
  kind: box_plot
  query: { language: kql, text: "cycle_time_hours : *" }
  layers:
    - id: boxes
      data_view: { index: delivery-prs, time_field: merged_at }
      columns:
        - { id: team, label: Team, op: terms, fields: [team], size: 8, order: { by: column, column: p50 } }
        - { id: p5, op: percentile, field: cycle_time_hours, percent: 5 }
        - { id: p25, op: percentile, field: cycle_time_hours, percent: 25 }
        - { id: p50, op: median, field: cycle_time_hours, format: { kind: number, suffix: " h" } }
        - { id: p75, op: percentile, field: cycle_time_hours, percent: 75 }
        - { id: p95, op: percentile, field: cycle_time_hours, percent: 95 }
        - { id: n, op: count }
      encoding: { as: box, group: team, low: p5, q1: p25, median: p50, q3: p75, high: p95, count: n, log_scale: true }
    - id: prs
      data_view: { index: delivery-prs, time_field: merged_at }
      documents: { limit: 3000, sort: merged_at }
      columns:
        - { id: team, op: value, field: team }
        - { id: hours, op: value, field: cycle_time_hours }
        - { id: ai, op: value, field: ai_assisted }
      encoding: { as: swarm, group: team, value: hours, color: ai, log_scale: true }
```

- **Boxes.** `q1` to `q3`, a thick line at the `median`, and whiskers to
  `low` and `high` when given. Rows follow the terms order. With `count`,
  each box says how many documents it covers, and a box over fewer than the
  dashboard's `min_samples` is dashed.
- **Beeswarm.** One dot per document in its group's row, moved up or down
  just enough that none overlap; a crowded row stays inside its band. It is
  honest at small numbers, where a box of eight PRs looks more precise than
  it is, and it shows two humps where a box can't. `color` colours dots by a
  value, with `series_styles` for labels and colours.
- **Never by person.** Lint refuses a `group`, `color` or `row` about a
  person (author, assignee, reviewer, …): group by team, repo or service.
- **PNG.** Box plots and state timelines are drawn on a canvas, so the
  panel's PNG button saves them.

### State timelines

`kind: state_timeline` shows what state each team, service or environment
was in over time: one bar per document from `start` to `end`, coloured by
`state`, in the row of its `row` value.

```yaml
content:
  type: chart
  kind: state_timeline
  layers:
    - id: incidents
      data_view: { index: delivery-incidents, time_field: created_at }
      documents: { limit: 500, sort: created_at }
      columns:
        - { id: team, op: value, field: team }
        - { id: opened, op: value, field: created_at }
        - { id: resolved, op: value, field: resolved_at }
        - { id: severity, op: value, field: severity }
      encoding:
        as: states
        row: team
        start: opened
        end: resolved
        state: severity
        series_styles: { sev1: { color: critical }, sev2: { color: serious }, sev3: { color: warning } }
```

- **Still open.** A document without an `end` (an incident not yet
  resolved) is still fetched, and its bar runs to now, faded. `text` is
  optional too.
- **Overlaps.** Bars at the same time in one row stack in lanes, so two
  incidents at once both show.
- **States** are listed by name in the legend, with colours from
  `series_styles` (status names such as `critical` work) or the palette.
- **Time axis.** Dashboard annotations are drawn, the cursor names the bar
  under it, and a drag zooms the dashboard to that range.

### Treemaps, waffles and calendars

- A **treemap** sizes rectangles by value: the first group, then the second inside it. A **waffle** shows shares as 100 squares. Both use the `pie` encoding, and Lens's treemap and waffle shapes convert. Mosaic stays a placeholder.
- A **calendar** shows one square per day, darker for more, in weeks from Monday, in the dashboard's time zone. Use a `date_histogram` with `interval: 1d`. It suits deployment cadence: weekends, freezes and busy weeks show at a glance.

### Chained controls

Controls narrow the ones after them, as Kibana's do by default: with
`group`, `team` and `repo` in that order, the team control offers only the
chosen group's teams, and the repo control only the chosen teams' repos.
Changing a control clears the ones after it, because their choices were
made under the old selection. Set `chain_controls: false` on the dashboard
to make every control independent (Kibana's `chainingSystem: NONE`).

### Ad-hoc filters

**+ Filter** in the toolbar adds a pill: a field, one or more values, and
"is" or "is not". The values offered are the field's most common ones under
the other filters. A pill narrows only the panels whose data has its field,
so a filter on `ai_assisted` narrows the PR panels and leaves the deployment
panels alone. Click a pill to invert it, or × to remove it. Pills are kept
in the URL (`f=`), so a filtered view can be shared. Fields about people
(author, reviewer, assignee and the like) are not offered: Teleplot has no
per-engineer views.

### Compare a selection (BubbleUp)

Charts with a time x axis have a **Compare** button. With it on, a drag
selects a box instead of zooming: a time range, and on a scatter or a
heatmap of log-histogram rows, a range of values too. Teleplot then
compares the documents in the box with all of the panel's documents (under
the same filters):

- **What sets them apart:** each keyword-like field, ranked by how differently its values are spread, half the summed differences in share (0% the same, 100% nothing in common). For example, "data: 54% of the selection, 13% overall".
- **Medians:** each numeric field's median in the selection and overall.
- **Left out:** fields about people (never ranked), and fields with more than 30 values (IDs).

On the seeded data, a box around the slow PRs on the cycle-time scatter
shows that they come mostly from the data and experiments teams, and that
their pickup, coding and review times are several times the median,
while their size is not different. With fewer than 10 documents selected
(or the dashboard's `min_samples`), the panel warns that differences may be
chance. Compare does not work on ES|QL panels.
