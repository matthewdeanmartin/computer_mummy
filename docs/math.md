# The math behind Computer Mummy

## How much time is left?

Consider a laptop still in use at **7.75 years**. The default model gives it **about two more years of active service**. A separate calculation gives a **6.4% chance of a covered part failing in the next year**. Both results can hold at once. A working laptop can be retired, and a broken laptop can be repaired.

### A budget for a laptop already in use

Suppose the report runs on 31 December 2026. Among laptops still in use at this age, the model gives the following replacement dates.

| Share replaced by then | Years from today | Rounded months | Calendar month |
|:---|---:|---:|:---|
| 25% | 0.865 | 10 | October 2027 |
| 50% | 1.990 | 24 | December 2028 |
| 75% | 3.727 | 45 | September 2030 |

Having the money ready in October 2027 would cover the later three quarters of modeled replacements. The median total service life for machines that made it this far is $7.75 + 1.99 = 9.74$ years. The middle 50% describes variation across machines. It gives no measure of how accurately we know the model parameters.

### What the program knows about this machine

The age $a$ is elapsed calendar days divided by 365.2425. The first usable date wins.

1. `--since YYYY-MM-DD` gives the date the machine entered service.
2. A matching Lenovo factory record gives the build date. A machine built in 2018 and sold in 2019 can appear a year older this way.
3. The CPU launch quarter or family introduction year gives an approximate vintage. The hardware can be much younger than the design.
4. The BIOS release date is a last resort. A firmware update can make an old PC look young.

Windows installation dates play no role. With no usable date, the program skips the replacement plan and uses age zero as the starting point for component estimates.

### Reading the report

Use `--full` to check the age source, device type and parts the program counted. Use `--json` for the unrounded values. The `replacement` object gives time in years and rounded months on the calendar. The `forecast` object gives probabilities as fractions, so 0.064 means 6.4%.

Both models have low confidence. They describe groups of machines and cannot tell when an individual computer will stop working.

## Time until replacement

Let $T$ be total time in active service, measured in years. The survival function $S(t)$ is the fraction of computers still in use at age $t$. We use a Weibull distribution with median $m$ and shape $k$. Writing it in terms of the median makes $S(m)=1/2$ easy to check.

$$
S(t) = \Pr(T>t) = 2^{-(t/m)^k}.
$$

| Computer | Median from new $m$ | Shape $k$ |
|:---|---:|---:|
| Laptop | 5 years | 1.7 |
| Desktop | 6 years | 2.1 |

Windows supplies the platform role. The fallback is a laptop. Use `--kind desktop` or `--kind laptop` to choose. The option `--typical-years 7` sets $m=7$ for this run. It means seven years **from new** and leaves the component model unchanged.

### Conditioning on continued use

A machine in use today has already reached age $a$. To find the fraction of these survivors still in use $r$ years later, divide the surviving fraction at $a+r$ by the fraction at $a$.

$$
\Pr(T>a+r \mid T>a) = \frac{S(a+r)}{S(a)}
= 2^{(a/m)^k-((a+r)/m)^k}.
$$

For a fraction $p$ replaced, set this ratio to $1-p$. Taking logarithms and solving for $r$ gives the remaining time to the $p$ quantile.

$$
r_p = m\left[\left(\frac{a}{m}\right)^k -
\frac{\ln(1-p)}{\ln 2}\right]^{1/k} - a.
$$

At $p=1/2$ the logarithm term simplifies. For the example laptop,

$$
r_{0.5} = (a^k+m^k)^{1/k}-a
= (7.75^{1.7}+5^{1.7})^{1/1.7}-7.75 \approx 1.990.
$$

At age zero this returns $m$. Even after the population median has passed, the answer stays positive. The code in `src/replacement.rs` rounds $12r_p$ to the nearest whole month and adds that many calendar months to the report date.

### Where the defaults come from

The [European Commission JRC review, pp. 21–22](https://publications.jrc.ec.europa.eu/repository/bitstream/JRC105156/20180115_-_jrc_technical_report_online_v02.pdf#page=21) reports typical use of five and six years. A [Swiss service-life study](https://doi.org/10.1111/jiec.12551) supports a five-year laptop median. Treating typical desktop life as a median is an assumption. We borrow only the residential shapes from [EPA's 2016 review, table 6](https://www.epa.gov/sites/default/files/2016-12/documents/electronic_products_generation_and_recycling_methodology_review_508.pdf#page=12). Those curves include storage and reuse, so the fit to active service is uncertain.

## How component risk changes with age

The second model asks whether at least one installed part will fail if use continues. It counts a repairable failure. It covers the board, CPU, memory modules and supported physical NVMe drives with SMART data. Batteries, displays, fans, accidents and software are outside its scope.

### Starting probabilities

For each part $i$, let $p_i$ be its assumed probability of failing during its first year. All models in a part category share the same starting value.

| Part | Assumed $p_i$ | Evidence |
|:---|---:|:---|
| Motherboard | 1.00% | [Puget 2024, field failures](https://www.pugetsystems.com/labs/articles/puget-systems-most-reliable-hardware-of-2024/) |
| CPU | 0.34% | [Puget 2016, Intel Core field failures](https://www.pugetsystems.com/labs/articles/most-reliable-pc-hardware-of-2016-872/) |
| Each RAM module | 0.16% | [Puget 2024, field failures](https://www.pugetsystems.com/labs/articles/puget-systems-most-reliable-hardware-of-2024/) |
| Each covered SSD | 0.89% | [Backblaze 2022, server boot SSDs](https://www.backblaze.com/blog/ssd-edition-2022-drive-stats-review/) |

Follow-up times vary in Puget's field data. Backblaze reports failures per drive-year. Converting both sources into first-year probabilities for a personal computer is an approximation.

### From odds to accumulated exposure

Write $o(p)=p/(1-p)$ for odds. Define the baseline cumulative hazard $H_i(t)$, a measure of exposure to failure over $t$ years. It can exceed one.

$$
w_i = o(p_i), \qquad H_i(t)=w_i t^b.
$$

The shared risk model below makes the probability of failure by age $t$ for a part observed from new equal to $H_i(t)/(1+H_i(t))$. Thus $H_i(t)$ equals the marginal odds, and $H_i(1)=w_i$ recovers the chosen first-year probability.

[SquareTrade's 2009 laptop study, figure 1](https://www.squaretrade.co.uk/htm/pdf/SquareTrade_laptop_reliability_1109.pdf#page=3) gives malfunction estimates of 4.7% at one year and 20.4% at three years, excluding accidents. To match the change in odds, solve $3^b=o(0.204)/o(0.047)$.

$$
b = \frac{\ln\!\left(o(0.204)/o(0.047)\right)}{\ln 3} \approx 1.500063.
$$

Transferring this whole-laptop trend to each part, to desktops and beyond year three is a modeling choice. The study supplies no direct estimate of those older-age risks.

### Ages and inventory

Each part starts with age $a_i=a$. Without `--since`, SSD power-on hours divided by $24 \times 365.2425$ can raise the drive's age if plausible. The age of RAM part `M471A4G43MB1-CTD` is capped at time since [Samsung's May 2018 guide](https://download.semiconductor.samsung.com/resources/product-guide/DDR4_Product_guide_May.18.pdf#page=10). Missing RAM inventory counts as one module. Run `--refresh` after a hardware change.

## What survival tells us

Some machines may be more failure-prone than others. The model gives all parts in a machine one unobserved multiplier $Z$, called **frailty**. Given $Z=z$, the parts fail independently, and part $i$ survives to age $t$ with probability $\exp[-zH_i(t)]$.

### Updating the multiplier

We start with $Z \sim \operatorname{Gamma}(1,1)$, using shape and rate. Its density is $e^{-z}$ for $z\geq0$. This choice gives mean one and substantial variation across machines. The variation is assumed. Integrating over this prior gives single-part survival from new,

$$
\int_0^\infty e^{-z H_i(t)}e^{-z}\,dz = \frac{1}{1+H_i(t)}.
$$

The program treats the installed parts as having survived their estimated ages without failure. The likelihood of that evidence given $z$ is $\exp[-z\sum_i H_i(a_i)]$. Multiplying by the prior and normalizing gives

$$
R=1+\sum_i H_i(a_i), \qquad
Z \mid \text{survival} \sim \operatorname{Gamma}(1,R).
$$

The updated mean is $1/R$. Survival favors lower values of $Z$ even as aging increases each part's baseline hazard. Each run recomputes $R$ from ages. Running the report twice on the same day adds no extra exposure.

### Looking ahead from today

For a horizon $h$ in years and a set of parts $B$, accumulate only the additional exposure over that interval.

$$
d_i(h)=H_i(a_i+h)-H_i(a_i), \qquad D_B(h)=\sum_{i\in B}d_i(h).
$$

The posterior density is $R e^{-Rz}$. Averaging the chance that every part in $B$ survives, then taking the complement, gives

$$
\begin{aligned}
\Pr(\text{no failure in }B \mid \text{survival})
&=\int_0^\infty e^{-z D_B(h)} R e^{-Rz}\,dz
=\frac{R}{R+D_B(h)},\\
\Pr(\text{at least one failure in }B \mid \text{survival})
&=\frac{D_B(h)}{R+D_B(h)}.
\end{aligned}
$$

For a single part, use $D_B=d_i$ and keep $R$ from the entire machine. For the combined risk, add the exposures before computing the probability. Multiplying the individual survival probabilities would ignore the dependence induced by sharing $Z$.

In `src/forecast.rs`, SMART warnings, media errors and Windows hardware events produce separate alerts. The code assigns no numerical penalty for these signals, RAM pressure or low free space.

## Why the old estimate was so long

Return to the 7.75-year-old laptop. Assume one motherboard, one CPU, one RAM module and one covered SSD, all the same age. Summing the four first-year odds gives $A=\sum_i w_i\approx 0.024095$. The common age simplifies the update.

$$
R=1+A a^b \approx 1.519921, \qquad
\operatorname{E}[Z \mid \text{survival}]=1/R\approx 0.658.
$$

### The numbers in the detailed report

For all four parts together, $D(h)=A[(a+h)^b-a^b]$. The three horizons start today.

| Time ahead $h$ | Added exposure $D(h)$ | Chance of at least one failure |
|:---|---:|---:|
| 1 year | 0.103814 | 6.4% |
| 3 years | 0.329468 | 17.8% |
| 5 years | 0.577224 | 27.5% |

For example, $0.103814/(1.519921+0.103814)\approx 0.06394$. The five-year figure includes the first three years. These are cumulative chances, so adding the rows would count some failures more than once.

### What happens if we extend the curve to 50%?

The old calculation asked when the chance of a first covered failure would reach one half. Solving $D(h)/(R+D(h))=1/2$ gives $D(h)=R$, hence

$$
h=\left(a^b+\frac{R}{A}\right)^{1/b}-a \approx 11.53\ \text{years}.
$$

That would put the first covered failure at a median total age of **19.28 years** for this example. The number comes from extrapolating a model based on sparse early-life data. There is a specific reason the tail stretches so far.

For a cohort with those same four parts from new, survival to age $t$ is $S_F(t)=1/(1+A t^b)$. Its instantaneous failure rate is

$$
-\frac{d}{dt}\ln S_F(t)=\frac{A b t^{b-1}}{1+A t^b}.
$$

This rate peaks at $t=((b-1)/A)^{1/b}\approx 7.55$ years, then declines toward zero. Under the assumed distribution of $Z$, the survivors increasingly consist of machines assigned very low risk. This is a consequence of the model. It provides no evidence that real laptops become safer as they age.

The app therefore stops the component forecast at five years. For budgeting, use the active-service estimate of **about two more years**. It allows for replacement while the computer still works.
