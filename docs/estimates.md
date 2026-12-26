# Reading the estimates

## When to budget for a new computer

The headline gives the median time until a computer of this age and type leaves active service. Half of modeled replacements come earlier and half later. The range covers the middle 50% of modeled dates. Its early end can help you decide when to have money set aside. An upgrade can happen while the machine still works, and a repair can keep it in use.

For example, the default laptop model gives a new machine five years. At age 7.75 years it gives about two more years, with a middle range of roughly 10 to 45 months. The estimate updates as the computer stays in use. The dates are rounded to the nearest month.

- Windows reports the platform role. If detection fails, the app assumes a laptop and says so in `--full`. Use `--kind desktop` or `--kind laptop` to override it for one run.
- Use `--since YYYY-MM-DD` for the start of service. Without a usable age the app asks for that date and skips replacement planning.
- Use `--typical-years 7` if you usually keep **new** computers seven years. This changes the population median for one run, leaving the component risk estimates alone.

### Evidence and assumptions

The [European Commission JRC review, pages 21–22](https://publications.jrc.ec.europa.eu/repository/bitstream/JRC105156/20180115_-_jrc_technical_report_online_v02.pdf#page=21) reports typical use of five years for notebooks and six for desktops. It also reports a five-year notebook median from a [Swiss service-life study](https://doi.org/10.1111/jiec.12551). We use five and six years as model medians. The desktop value is an assumption based on typical life.

We borrow only the Weibull shape parameters from the residential computer rows in [EPA's 2016 methodology review, table 6](https://www.epa.gov/sites/default/files/2016-12/documents/electronic_products_generation_and_recycling_methodology_review_508.pdf#page=12). Those curves include storage and reuse, so transferring their shapes to active use is a rough approximation. Their original time scales are discarded. The model uses shape 1.7 for laptops and 2.1 for desktops.

For median life from new `m`, shape `k` and current age `a`, the [replacement model](https://github.com/matthewdeanmartin/computer_mummy/blob/main/src/replacement.rs) uses survival `S(t) = 2^(-(t/m)^k)`. It finds the remaining time `r` at each percentile `p` by solving `S(a+r)/S(a) = 1-p`. This accounts for the machine having stayed in use to its current age. The resulting dates are planning estimates with low confidence, particularly for very old equipment. They do not measure your workload, performance expectations, or repair costs.

## Separate component risk estimates

`--full` estimates the chance that at least one covered part will fail within one, three and five years of the snapshot. A repairable failure counts. The model excludes the display, battery, cooling system, accidents and software. The earlier long-term extrapolation to first component failure has been removed. Component risks do not set the replacement date.

The [offline model](https://github.com/matthewdeanmartin/computer_mummy/blob/main/src/forecast.rs) uses these population figures as rough first-year probabilities. Puget reports field failures among components sold, with varying follow-up. Treating those percentages as one-year probabilities is an assumption. Backblaze reports failures per drive-year, which we approximate as a one-year probability.

| Part | Baseline | Evidence |
| --- | ---: | --- |
| Motherboard | 1.00% | [Puget Systems 2024, motherboards in the field](https://www.pugetsystems.com/labs/articles/puget-systems-most-reliable-hardware-of-2024/) |
| CPU | 0.34% | [Puget Systems 2016, Intel Core i3/i5/i7 field failures](https://www.pugetsystems.com/labs/articles/most-reliable-pc-hardware-of-2016-872/) |
| RAM, per module | 0.16% | [Puget Systems 2024, memory in the field](https://www.pugetsystems.com/labs/articles/puget-systems-most-reliable-hardware-of-2024/) |
| SSD, per physical NVMe disk with SMART data | 0.89% | [Backblaze 2022, lifetime annualized failure rate of server boot SSDs](https://www.backblaze.com/blog/ssd-edition-2022-drive-stats-review/) |

The same class averages apply across models. We assume one RAM module if inventory is missing. Ordinary startup reuses the last detailed inventory, so run `--refresh` after a hardware change. SMART warnings, rising media errors and WHEA events appear as separate alerts. These sources give no reliable conversion from a logged event to an individual component's failure probability. Free space and RAM usage carry no failure penalty.

### Estimating age

The report displays the age used for the forecast and where it came from. The Windows install date has no effect. The first available source wins.

1. `--since YYYY-MM-DD` supplies a known in-service date for this run.
2. On Lenovo PCs the app reads `MFGDATE` in both registry views of `HKLM\SOFTWARE\Lenovo\MachineInfo`. It checks that the manufacturer is Lenovo and the machine type and model match the firmware. A build date can predate a sale.
3. The offline lookup uses launch quarter for the [Intel i7-8750H](https://www.intel.com/content/www/us/en/products/sku/134906/intel-core-i78750h-processor-9m-cache-up-to-4-10-ghz/specifications.html) and [i5-8300H](https://www.intel.com/content/www/us/en/products/sku/134876/intel-core-i58300h-processor-8m-cache-up-to-4-00-ghz/specifications.html). For other recognized models it uses the middle of the approximate family introduction year. See [Intel Core generations](https://www.itechtics.com/processor-generations/?upm_export=html) and [AMD Ryzen series](https://www.itechtics.com/amd-processor-generations/). Coverage includes common Core i generations 2–14, Core Ultra series 1–3, and four-digit Ryzen 1000–9000 numbers. A family can be years older than a particular PC.
4. The BIOS release date is a fallback. Firmware updates can make this underestimate age. With no usable date the model assumes age zero and says so.

The three probabilities are cumulative from the same report date. The five-year figure already includes the first three years. The same baselines apply to machines with different CPUs, so PCs with similar ages and counts of memory modules and supported drives can have very similar results. At older ages the assumed survival effect can even outweigh aging and decrease the modeled component risk.

By default parts share the platform age. For the M471A4G43MB1-CTD we cap that age at the time since [Samsung's May 2018 product guide](https://download.semiconductor.samsung.com/resources/product-guide/DDR4_Product_guide_May.18.pdf#page=10). SSD power-on time supplies a lower bound for that drive. Replacements and firmware updates can skew the estimates.

### How survival changes the odds

Each part has cumulative hazard `H(t) = p/(1-p) × t^b` before adjusting for machine-specific risk. The age exponent `b` comes from the change in malfunction odds between one year (4.7%) and three years (20.4%) in [SquareTrade's 2009 laptop study, figure 1](https://www.squaretrade.co.uk/htm/pdf/SquareTrade_laptop_reliability_1109.pdf#page=3). We use the ratio of those odds to fit the curve. Applying that shape to individual parts and extending it beyond three years are assumptions.

The model gives the machine a shared, unobserved risk multiplier with a Gamma prior of shape 1 and rate 1. Assuming the installed parts have survived their estimated ages, the posterior rate becomes `R = 1 + sum(H(age))` and the mean multiplier becomes `1/R`. For a future interval, sum the increases in cumulative hazard for the parts of interest to get `D`. The conditional failure probability is `D/(R+D)`. This gives survivors credit while still allowing wear to increase with age. The calculation starts from the same prior every time so opening more shells adds no survival evidence.
