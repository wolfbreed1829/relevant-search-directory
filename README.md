# Relevant Search Directory Investment Atlas

[Open the investor presentation](https://wolfbreed1829.github.io/relevant-search-directory/#/investor) · [Explore the full atlas](https://wolfbreed1829.github.io/relevant-search-directory/) · [Download the two-page investor brief](https://wolfbreed1829.github.io/relevant-search-directory/assets/investor-brief.pdf)

An interactive investor presentation for a proposed global local-search directory. The founder is based in India and proposes hiring a US-based search and advertising team. Miami, Florida is the first city pilot. The presentation distinguishes the founder’s offer, illustrative projections, external market evidence and operating results still to establish.

The [investor introduction](https://wolfbreed1829.github.io/relevant-search-directory/#/investor) follows a Miami service call, lets readers model a merchant sale and shows how the first 90 days fit within the investment cap. Investors can [prepare a founder discussion](https://wolfbreed1829.github.io/relevant-search-directory/#/conversation) with questions about the pilot, capital or merchant economics. The discussion page prepares an email draft or a note to copy into an existing conversation.

## Local preview

From the checkout, use Rust 1.94 or newer, the wasm32-unknown-unknown target and Trunk 0.21.14.

```powershell
rustup target add wasm32-unknown-unknown
$env:NO_COLOR = 'true'
trunk serve --release --port 8080
```

Open the [local atlas](http://localhost:8080/). Trunk refreshes it after each successful build. Install Trunk if needed with `cargo install --locked trunk --version 0.21.14`.

## Investor navigation

- Select a district from the map or keyboard-accessible list. Six districts cover the product model, Miami pilot, global markets, US-based team, capital plan and evidence. [District atlas](https://wolfbreed1829.github.io/relevant-search-directory/#/atlas)
- Follow a five-stop introduction through the product, the Miami customer journey, the pilot budget, unit economics and funding request. [Guided investment case](https://wolfbreed1829.github.io/relevant-search-directory/#/guide/product-model)
- Compare 11 country plans and 22 local service tests. Initial markets are the US and Canada. Expansion candidates are the UK, Germany, UAE, Singapore, Egypt, Saudi Arabia, India, Australia and Brazil. Dubai is a city in the UAE plan. The four added markets include dated business-activity indicators linked to their original publishers. [Global markets](https://wolfbreed1829.github.io/relevant-search-directory/#/markets)
- Copy an investor introduction link or open an email draft. The local preview uses the hosted investor URL. Readers can start the guided case or open the brief. The page-link button separately copies the current route. [Referral page](https://wolfbreed1829.github.io/relevant-search-directory/#/refer)
- Print the current cash assumptions from the [interactive brief](https://wolfbreed1829.github.io/relevant-search-directory/#/brief) or download the [two-page base-case PDF](assets/investor-brief.pdf). The [evidence register](https://wolfbreed1829.github.io/relevant-search-directory/#/evidence) tracks sources, founder confirmations and outstanding diligence.

## Financial assumptions

Edit [data/assumptions.json](data/assumptions.json). Its guide describes the units, scenario ordering and cash timing. Reload the atlas to load new file defaults. In-browser edits last for the current visit. Share links preserve location, while each reader starts with their own financial assumptions.

The founder is offering free basic business listings throughout launch months 1–6 to build local participation. Measure verified listings, qualified inquiries and merchant responses. Businesses can separately opt into sponsored placement or the $100/month website and active marketing package from launch. Any placement rank can purchase the package. The [unit economics model](https://wolfbreed1829.github.io/relevant-search-directory/#/economics) counts paid orders only. Delivery cost is editable. The three monthly sponsored positions are sold per actively marketed city-category. Full sell-through produces $220 per city-category under the defaults. The model assumes no automatic conversion to a paid listing after month six.

The founder set a total investment cap of $100,000. The [capital plan](https://wolfbreed1829.github.io/relevant-search-directory/#/capital-plan) supports lean, base and expansion. The requested investment is the lesser of the cap and the amount needed to maintain the selected cash reserve. Any excess appears as an unfunded amount. The 12-month base case includes $95,000 of operating spend and a $5,000 cash reserve with zero assumed collections. Its first 90 days use $24,475. To fit the cap, the base scenario budgets for editorial support in months 2–7, content production in months 1–6 and US paid media in months 2–8. The nine optional expansion envelopes can be selected individually. The INR-per-USD rate applies to the optional India test. Contractor rates, local test envelopes, collections and the reserve require founder validation.

Founder inputs still needed include legal entity, product readiness, biography, traction, opening cash, contracts, fulfillment scope, operating costs and investment terms. The public investor contact is [thomas@relevantsearchmedia.com](mailto:thomas@relevantsearchmedia.com).

## Static release

```powershell
cargo test --locked
$env:NO_COLOR = 'true'
trunk build --release --public-url ./
python -m http.server 8081 --bind 127.0.0.1 --directory dist
```

This repository serves GitHub Pages from the `docs/` folder on `main`. After changing the source, regenerate the published files with `trunk build --release --public-url ./ --dist docs`, keep an empty `docs/.nojekyll` file and commit the updated source and site together.

To use another host, deploy the contents of `dist/` to a static host, including the WebAssembly, runtime assumptions and assets. Serve the module as `application/wasm`. Relative assets and hash routes work at the root or under a subdirectory. To refresh the PDF, print the default brief from a clean browser session using its print stylesheet.

## Design and geography

The numbered navigation, boxed map and inspector, guided route and calculators follow the [Saber ecosystem reference repository](https://github.com/wolfbreed1829/saber-ecosystem-demo). The application uses Rust, Leptos, WebAssembly and Trunk. Fonts and OFL licenses are served locally from `assets/fonts/`. The original illustrative Miami cityscape is separate from the geographic maps.

Both geographic views use the same raster and transform. The map spans 180°W to 180°E and 85°N to 65°S. From the top-left, horizontal position is (longitude + 180) / 360 and vertical position is (85 − latitude) / 150. Miami is placed at 25.7617°N, 80.1918°W. Worldwide city pins identify proposed study locations. The other five district tiles are navigation controls. Political boundaries use [Natural Earth](https://www.naturalearthdata.com/downloads/50m-cultural-vectors/50m-admin-0-countries-2/).

Night lights use the [NASA Earth Observatory 2016 Black Marble composite](https://science.nasa.gov/earth/earth-observatory/earth-at-night/maps/). Rebuild the locally served image with Pillow, NumPy and [the map rendering script](scripts/build_basemap.py).

The [opening service-van scene](assets/miami-service.webp) is an ImageGen illustration. Its [social preview crop](assets/investor-preview.jpg) accompanies shared links.

<details><summary>Opening illustration prompt</summary>

Use case: photorealistic-natural. Create a landscape 3:2 editorial photograph for the hero of Relevant Search Directory’s investor presentation about a proposed Miami local-services pilot. Twilight outside a modest single-story South Florida home. A professional plumber in a dark navy work shirt stands next to the open rear of an unbranded midnight teal service van, looking thoughtfully at a phone before a residential call. Natural three-quarter profile framed from waist up, the worker on the right-center of the photo, hands anatomically credible. Tidy shelves of real copper elbows and fittings at left, warm amber practical task light inside the van, palm silhouettes and a distant softly lit Miami residential street, deep blue evening sky. Shoot like understated, premium business editorial photography on a 50mm lens, believable human face, subtle film grain, authentic tools, deep tonal contrast with clean teal shadows and warm highlights. Compose to work as a rectangular 3:2 picture or cropped to near square. Keep the top and lower 12 percent uncluttered. No lettering, logos, interface, visible phone screen, montage, border, or added typography.

</details>
