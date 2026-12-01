## Ara benchmark

| Metric | Result |
|---|---|
| Launch to UI ready | 570 ms |
| Open a New Tab | 0.16 ms |
| Switch tabs (median) | 0.64 ms |
| Page load, click to loaded (median of 10) | 822 ms |

### Typed, then Enter (page pre-loaded while typing)

| Page | Enter → on screen |
|---|---|
| en.wikipedia.org | 0.7 ms |
| github.com | 1.0 ms |
| www.theverge.com | 1.2 ms |

### Cold loads (nothing pre-loaded)

| Page | Click → loaded | Server response | Content ready | Fully loaded |
|---|---|---|---|---|
| example.com | 137 ms | 0 ms | 31 ms | 33 ms |
| en.wikipedia.org | 3403 ms | 44 ms | 186 ms | 3336 ms |
| news.ycombinator.com | 648 ms | 510 ms | 529 ms | 530 ms |
| github.com | 777 ms | 644 ms | 905 ms | 933 ms |
| developer.mozilla.org | 92 ms | 0 ms | 79 ms | 80 ms |
| www.bbc.com | 579 ms | 177 ms | 332 ms | 509 ms |
| www.theverge.com | 822 ms | 42 ms | 332 ms | 754 ms |
| www.reddit.com | 1644 ms | 166 ms | 618 ms | 1569 ms |
| www.nytimes.com | 1711 ms | 753 ms | 1543 ms | 1635 ms |
| www.youtube.com | 1306 ms | 0 ms | 920 ms | 958 ms |
