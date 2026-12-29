# What is still to be ported

The registries below come first, in this order. "Left" counts what has no
equivalent here yet. Only projects under the plain MIT License are ported, and
each group's files end with the notice of their project.

| Registry | Total | Done | Left |
|---|---|---|---|
| Evil Charts | 15 | 15 | 0 |
| Cult UI | 154 | 154 | 0 |
| Motion Primitives | 33 | 33 | 0 |
| Kibo UI | 40 | 38 | 1 |
| Fancy Components | 45 | 45 | 0 |
| Prompt Kit | 23 | 22 | 0 |
| Kokonut UI | 143 | 143 | 0 |
| Chanhdai (ncdai) | 68 | 66 | 0 |
| ElevenLabs UI | 28 | 28 | 0 |
| Bklit UI | 62 | 62 | 0 |
| Dice UI | 53 | 51 | 2 |
| Wigggle UI | 109 | 109 | 0 |
| assistant-ui | 151 | 0 | at most 151 |

Kibo's sandbox and Prompt Kit's JSX preview are not possible: they run
JavaScript. Chanhdai's Carbon ads and Twemoji load a script and pictures from
the web. ElevenLabs' conversation is `promptkit/chat_container` here, and
Dice's mask input is `input_mask`. Of Chanhdai's, text-swap is
`motionprimitives/text_loop`, scroll-fade-effect is `diceui/scroller`,
toc-minimap is `fluid/table_of_contents`, logos-carousel and social-proof-01 are
`cult/logo_carousel`, social-proof-02 is `ncdai/swap_grid`,
testimonials-marquee is `magicui/marquee` with testimonials, share-menu is
`menu`, brand-assets-menu is `context_menu`, not-found-01 is `empty` (without
its game), and typography is `typography`.

Bklit draws what a chart says beside its values as parts to put into a chart.
Here band, callout, chart-callout, deadline, markers, projection-line,
reference-area, trend-line and weekends are the notes of one component,
`bklit/annotated_chart`; background and patterns are `bklit/pattern`, gradients
are `evilcharts/texture`, choropleth-chart and globe-chart are
`bklit/region_map`, bar-depth is `bklit/glass_bars`, ring-chart and
particle-reveal are `bklit/particle_rings`, shader-reveal is
`bklit/light_reveal`, the stat cards are `bklit/stat_flow` and `bklit/map_stat`,
and both dashboards are examples of `bklit/dashboard`.

Of Cult's, canvas-fractal-grid and bg-animated-fractal-dot-grid are both
`cult/dot_field`, gradient-button-group is `cult/ring_nav`, tabs-illustration is
`cult/illustrated_tabs` with `cult/light_grid`, and apple-pro-display-xdr is
`cult/display` with a dock on its screen. Fancy's cursor-attractor-and-gravity
is `fancy/gravity`. Kokonut's ai-3d-model is `kokonutui/model_studio`,
drape-background is `kokonutui/curtain`, and rain-glass-background is
`kokonutui/rain_window`.

Most of Wigggle's 109 entries are the same widget in another style, so they are
one component here with the options that differ:

| Entries | Components in `wigggle` |
|---|---|
| calendar | `month`, `agenda`, `up_next`, `day_strip`, `day_plan`, `event` |
| clock | `clock`, `digital_clock`, `world_clocks`, `alarms`, `timer` |
| dashboard | `visitors`, `site_stats`, `deployment`, `facts`, `quick_task`, `spark` |
| finance, stocks | `net_worth`, `spending`, `bills`, `ring`, `stock`, `watchlist`, `portfolio` |
| media | `now_playing`, `cover_player`, `playlist`, `albums`, `control_wheel`, `direction_pad` |
| productivity | `todo`, `streaks`, `habit`, `goals`, `quick_task`, `timer`, `app_usage` |
| sale | `coupon`, `scratch_card`, `email_offer`, `shipping` |
| sports | `score`, `fixtures`, `box_score`, `innings` |
| weather | `weather`, `forecast`, `sky` |

"At most" means that the entries were not compared one by one yet: many of
assistant-ui's exist in other groups here (`toolui`, `promptkit`, `kokonutui`).

## What is left, by name

- **Kibo UI**: editor.
- **Dice UI**: editor, presentation.
- **assistant-ui**: compare each element, then make a group for the new ones.
