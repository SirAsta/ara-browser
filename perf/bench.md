## Ara benchmark

| Metric | Result |
|---|---|
| Launch to UI ready | 581 ms |
| Open a New Tab | 0.29 ms |
| Switch tabs (median) | 0.31 ms |
| Page load, click to loaded (median of 10) | 862 ms |

### New Tab → type quickly → Enter (search results on screen)

| Search | Enter → first paint |
|---|---|
| "hi" | 111 ms |
| "weather" | 114 ms |
| "rust" | 97 ms |

### Typed, then Enter (page pre-loaded while typing)

| Page | Enter → on screen |
|---|---|
| en.wikipedia.org | 0.5 ms |
| github.com | 1.1 ms |
| www.theverge.com | 0.9 ms |

### Cold loads (nothing pre-loaded)

| Page | Click → loaded | Server response | Content ready | Fully loaded |
|---|---|---|---|---|
| example.com | 107 ms | 0 ms | 43 ms | 45 ms |
| en.wikipedia.org | 3358 ms | 43 ms | 149 ms | 3299 ms |
| news.ycombinator.com | 687 ms | 552 ms | 573 ms | 573 ms |
| github.com | 728 ms | 541 ms | 797 ms | 824 ms |
| developer.mozilla.org | 72 ms | 0 ms | 70 ms | 71 ms |
| www.bbc.com | 557 ms | 173 ms | 344 ms | 486 ms |
| www.theverge.com | 862 ms | 36 ms | 304 ms | 809 ms |
| www.reddit.com | 1331 ms | 187 ms | 709 ms | 1264 ms |
| www.nytimes.com | 1452 ms | 514 ms | 1282 ms | 1367 ms |
| www.youtube.com | 943 ms | 0 ms | 695 ms | 696 ms |
