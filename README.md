# Nitya Panchang

A simple Hindu panchang for every day and any place in the world. It is a *drik*
panchang: it works out the real positions of the Sun, Moon and grahas, on your own
computer, so it needs no internet.

Made with [ruvi](https://github.com/prolaxu/ruvi) (the window) and
[astroeph](https://github.com/Astroeph/astroeph) (the sky: NASA JPL DE440).

**Download:** [Linux](https://github.com/prolaxu/nitya-panchang/releases/latest/download/Nitya-Panchang-linux-x86_64.AppImage) · [Windows](https://github.com/prolaxu/nitya-panchang/releases/latest/download/Nitya-Panchang-windows-x64.exe) · [Mac](https://github.com/prolaxu/nitya-panchang/releases/latest/download/Nitya-Panchang-mac-universal.dmg)

![The Day page: the time of day, tithi, nakshatra, muhurtas and choghadiya](docs/day.png)

| | |
| --- | --- |
| ![The festivals of the year, with its eclipses](docs/festivals.png) Festivals and eclipses | ![The month in Gujarati](docs/month.png) The month, in Gujarati |
| ![Good days for a wedding](docs/muhurat.png) Muhurat | ![Where each graha is now](docs/degrees.png) The degrees of the grahas |
| ![Degrees by tithi in Hindi, as in a printed panchang](docs/book.png) As in a printed panchang, in Hindi | ![The Day page in Tamil](docs/day-tamil.png) The day, in Tamil |

- **Now:** the choghadiya, tithi and Rahu Kaal of this moment, and how long is left.
- **The day:** tithi, nakshatra, yoga and karana with their ends, the rising and
  setting of the Sun and Moon, Brahma and Abhijit Muhurta, Rahu Kaal, Yamaganda,
  Gulika, and the choghadiya of day and night.
- **The month:** the tithi of every day, with festivals, Ekadashis and Sankrantis.
- **The year:** all festivals and fasts, with a search in your language or English.
- **Grahan:** the eclipses of the Sun and Moon as your place sees them, with their
  times and sutak, on the day, in the month and the year, in the calendar file and as
  a reminder an hour before sutak. The app says so when one can't be seen.
- **Muhurat:** good days for a wedding, griha pravesh, a new vehicle or property,
  three months at a time.
- **Family:** birthdays, anniversaries and shraddha by tithi, and the day of each
  this year.
- **Degrees:** where each graha is now, at sunrise, sunset or any time you type, as
  degree, rashi, minutes and seconds, with nakshatra and pada; every hour from sunrise
  to sunset; an ephemeris of the whole month, with the times at which they enter a new
  rashi; or a half month as in printed panchangs, by tithi, in rashi, ansha, kala and
  vikala at sunrise.
- **Reminders** (Linux): on the evening before a festival, fast or family date, and
  before Rahu Kaal. Off until you turn them on in the settings.
- **Save or print** a page as a picture or a PDF, and the festivals of a year or ten
  years of family dates as a calendar file for Google Calendar, Outlook or a phone.
- **Any place:** pick a country, then its city or village, or type a latitude and
  longitude. The search knows the scripts of India, old names like Benares, and
  most typing mistakes.
- **14 languages:** English, Hindi, Sanskrit, Marathi, Gujarati, Bengali, Assamese,
  Odia, Punjabi, Tamil, Telugu, Kannada, Malayalam and Nepali.
  Numbers are in the digits of the language, or in 123 if you like.
- 12 or 24 hours, months that end at the full or the new moon.

Keys: left and right move a day, month or year, `T` today, `D` day, `M` month.

## Download

| Your computer | Download | Then |
| --- | --- | --- |
| **Linux**, 64-bit, from 2022 on | [**Nitya-Panchang-linux-x86_64.AppImage**](https://github.com/prolaxu/nitya-panchang/releases/latest/download/Nitya-Panchang-linux-x86_64.AppImage) | Allow it to run (`chmod +x`, or in its properties) and open it |
| **Windows** 10 or 11, 64-bit | [**Nitya-Panchang-windows-x64.exe**](https://github.com/prolaxu/nitya-panchang/releases/latest/download/Nitya-Panchang-windows-x64.exe) | Open it, there is nothing to install |
| **Mac**, Apple silicon or Intel, macOS 11 or newer | [**Nitya-Panchang-mac-universal.dmg**](https://github.com/prolaxu/nitya-panchang/releases/latest/download/Nitya-Panchang-mac-universal.dmg) | Drag the app to Applications |

[All releases](https://github.com/prolaxu/nitya-panchang/releases), with what is new and the checksums (`SHA256SUMS`).

The programs aren't signed with a paid certificate, so the first time Windows says
"Windows protected your PC" (choose *More info*, *Run anyway*), and a Mac refuses to
open it (*System Settings*, *Privacy & Security*, *Open Anyway*).

## Build

```sh
cargo run --release         # try it
./packaging/install.sh      # add it to your menu (Linux)
```

`PICTURES=$PWD/docs cargo test readme_pictures` draws the pictures above again.

A tag like `v0.1.0` makes `.github/workflows/release.yml` build all three and publish
them.

## How it counts

- Lahiri ayanamsha. Tithis are geocentric. The day runs from sunrise to sunrise.
- Sunrise is the Sun's upper edge with refraction. The Moon's rising counts its
  centre without refraction, as drikpanchang.com does.
- Festivals follow the sunrise, midday, dusk or midnight of *your* place, so a
  date can differ from India's.
- Families and temples differ on some dates (Smarta or Vaishnava Ekadashi, for
  one). Ask your own tradition when it matters.
- Years 1900 to 2100.
- Muhurat checks what is the same for everyone: nakshatra, tithi, weekday, yoga,
  karana, the lunar and solar month, Chaturmas, and Jupiter and Venus near the Sun.
  The lagna and the horoscopes of the people are for a priest.
- A birthday by tithi is on the day whose sunrise has the tithi, a shraddha on the
  day whose afternoon has it. What happened in an adhika month is kept in the
  usual one.
- An eclipse is kept only where it can be seen, while the Sun or Moon is up. Those of
  the Moon in the outer shadow only are left out. Day and night have four praharas
  each: sutak begins four before the one in which an eclipse of the Sun is first seen,
  and three before that of the Moon; for children, the old and the sick, one before.
  Those of the Moon can begin and end a minute away from drikpanchang.com's times.
- Rahu and Ketu are the mean nodes.
- drikpanchang.com's Lahiri ayanamsha is about 14 seconds of arc larger than the one
  here, so a slow planet can enter a rashi some minutes apart.

## Reminders

A small process without a window, `nitya-panchang --remind`, shows them, so that they
also come while the app is closed. Turning them on starts it, now and with the
desktop (`~/.config/autostart/nitya-panchang-reminders.desktop`); turning both off
ends it within a minute and removes that file. It needs `notify-send`.
The family is in `people.txt` beside `settings.txt`, in `~/.config/nitya-panchang`;
nothing leaves the computer.

## Languages

Each language is one text file in `lang/`. To correct a word, change it there and
build again. To add a language, copy `lang/en.txt`, translate what is right of each
`=`, and add its code to the list in `src/lang.rs`; the tests find what is missing.
The letters come from the fonts of the computer.

## Places

`data/places.z` is made from [GeoNames](https://www.geonames.org), under
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), by `tools/places.py`:
225,000 towns of the world, most with 500 people or more. `data/villages/` has another
730,000 places, for India, Nepal, Bangladesh, Sri Lanka, Pakistan, Bhutan,
Mauritius, Fiji, Guyana, Trinidad and Tobago, and Suriname. They are unpacked only
while you choose a place.

## Tests

`cargo test` compares with drikpanchang.com (two whole days, in New Delhi and New
York, and 88 festival dates of 2026 and 2027) and with a published panchang over
2021 to 2034, checks the muhurat rules against its dates of 2026 and 2027, checks
every language and place, and drives the window. `SHOTS=folder` also saves
screenshots; with it, take a few languages at a time: `LANGS=hi,ta`.

## Code

| | |
| --- | --- |
| `src/astro.rs` | Angles of the Sun and Moon, and when they cross a boundary |
| `src/panchang.rs` | A day's panchang, and the rules for festivals |
| `src/eclipse.rs` | Eclipses, what a place sees of them, and sutak |
| `src/names.rs` | When each festival is, and which name belongs to what |
| `src/muhurta.rs` | The rules for good days |
| `src/people.rs` | Family dates by tithi |
| `src/lang.rs`, `lang/` | The languages |
| `src/voice.rs` | Dates, times and names in words, as the user chose |
| `src/share.rs`, `src/remind.rs` | Pictures, PDFs and calendar files; reminders |
| `src/places.rs`, `src/settings.rs` | The places of the world, and what the user chose |
| `ui/` | The window: pages, components, and the stores behind them, one for each page |

## License

AGPL-3.0-only, as astroeph is. The place data is GeoNames', CC BY 4.0.

## For users in Nepal

**This app may not match the official Nepali patro, and doesn't claim to.** In Nepal,
the Nepal Panchanga Nirnayak Bikas Samiti approves the panchangas and decides the dates
of festivals. Its decisions rest on the judgement of its experts and on tradition, and
traditional panchangas may follow older methods such as the Surya Siddhanta. This app
only calculates, from the real positions of the Sun and Moon (*drik*), so a tithi can
end at another time, and a festival can fall on another day. It has no Bikram Sambat
dates or public holidays of Nepal, and it isn't approved by the Samiti.

For festivals, rituals and holidays in Nepal, please follow the patro approved there.

**नेपालका प्रयोगकर्ताका लागि:** यो एप नेपालको आधिकारिक पात्रोसँग नमिल्न सक्छ, र मिल्छ भन्ने
हाम्रो दाबी पनि छैन। नेपालमा पञ्चाङ्ग स्वीकृत गर्ने र चाडपर्वको मिति तोक्ने काम नेपाल पञ्चाङ्ग
निर्णायक विकास समितिले विज्ञको निर्णय र परम्पराका आधारमा गर्छ। परम्परागत पञ्चाङ्ग सूर्यसिद्धान्त
जस्ता पुराना विधिमा पनि आधारित हुन सक्छन्। यो एपले भने सूर्य र चन्द्रमाको वास्तविक स्थिति (दृक्)
बाट मात्र गणना गर्छ। त्यसैले तिथि सकिने समय र चाडपर्वको दिन फरक पर्न सक्छ। यो एप समितिबाट
स्वीकृत होइन। नेपालमा चाडपर्व, पूजाआजा र बिदाका लागि त्यहाँको स्वीकृत पात्रो हेर्नुहोस्।

## Credits

The data in the app and what it asks for are in [`NOTICE`](NOTICE).
This app isn't connected with drikpanchang.com, the owner of the trademark "Drik
Panchang". Dates published there were only used to check the results. The dates that `tests/all/muhurta.rs`
compares with are theirs, so they aren't in this repository, and those tests pass over
them if the file is missing.
