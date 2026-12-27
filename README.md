# Nitya Panchang

A simple Hindu panchang for every day and any place in the world. It is a *drik*
panchang: it works out the real positions of the Sun, Moon and grahas, on your own
computer, so it needs no internet.

Made with [ruvi](https://github.com/prolaxu/ruvi) (the window) and
[astroeph](https://github.com/Astroeph/astroeph) (the sky: NASA JPL DE440).

**Download:** [Linux](https://github.com/prolaxu/nitya-panchang/releases/latest/download/Nitya-Panchang-linux-x86_64.AppImage) · [Windows](https://github.com/prolaxu/nitya-panchang/releases/latest/download/Nitya-Panchang-windows-x64.exe) · [Mac](https://github.com/prolaxu/nitya-panchang/releases/latest/download/Nitya-Panchang-mac-universal.dmg)

![The Day page: the time of day, tithi, nakshatra, muhurtas and choghadiya](docs/day.png)

- **Now:** the choghadiya, tithi and Rahu Kaal of this moment, and how long is left.
- **The day:** tithi, nakshatra, yoga and karana with their ends, the rising and
  setting of the Sun and Moon, Brahma and Abhijit Muhurta, Rahu Kaal, Yamaganda,
  Gulika, Bhadra, and the choghadiya of day and night.
- **Fasts and pujas:** when to break an Ekadashi fast (parana), moonrise on Sankashti
  Chaturthi, and the hours for Pradosh, Diwali, Shivaratri, Janmashtami, Ganesh
  Chaturthi, Raksha Bandhan, Holika Dahan and others, on their day.
- **The month:** the tithi of every day and when it ends, also one that begins and ends
  between two sunrises, the shape of the Moon, with festivals, Ekadashis and Sankrantis.
- **The year:** the next festival with the days until then, and all festivals and fasts,
  the coming months first, by kind or with a search in your language or English.
- **Grahan:** the eclipses of the Sun and Moon as your place sees them, with their
  times and sutak, on the day, in the month and the year, in the calendar file and as
  a reminder an hour before sutak. The app says so when one can't be seen.
- **Muhurat:** good days for a wedding, griha pravesh, a new vehicle or property,
  three months at a time.
- **A click on any day,** in the month, the year, the good days or the coming festivals,
  shows it in short: the five limbs, what is kept, and the Sun and Rahu Kaal.
- **Degrees:** where each graha is now, at sunrise, sunset or any time you type, as
  degree, rashi, minutes and seconds, with nakshatra and pada, the kundali of that
  moment and when each lagna begins; a table of the whole month, with the times at
  which they enter a new rashi; and the panchang of half a month in one table, as in
  the printed ones.
- **Reminders** (Linux): on the evening before a festival or fast, and before
  Rahu Kaal. Off until you turn them on in the settings.
- **Save or print** a page as a picture or a PDF, and the festivals of a year
  as a calendar file for Google Calendar, Outlook or a phone.
- **Any place:** pick a country, then its city or village, or type a latitude and
  longitude. The search knows the scripts of India, old names like Benares, and
  most typing mistakes.
- **14 languages:** English, Hindi, Sanskrit, Marathi, Gujarati, Bengali, Assamese,
  Odia, Punjabi, Tamil, Telugu, Kannada, Malayalam and Nepali.
  Numbers are in the digits of the language, or in 123 if you like.
- 12 or 24 hours, months that end at the full or the new moon, light or dark colors.

Keys: left and right move a day, month or year, `T` today, `D` day, `M` month,
`G` to go to any date.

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

`PICTURES=$PWD/docs cargo test readme_picture` draws the picture above again.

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
- An Ekadashi fast is broken on the next day, after the first quarter of Dwadashi (Hari
  Vasara) and before Dwadashi ends: in the first fifth of the day, or else after its
  middle one. Lakshmi Puja is at dusk (Pradosh) while Vrishabha rises and Amavasya
  lasts. Rakhi is tied, and Holika lit, once Bhadra is over. Where the Sun doesn't rise
  or set that day, no such times are shown.
- Muhurat checks what is the same for everyone: nakshatra, tithi, weekday, yoga,
  karana, the lunar and solar month, Chaturmas, and Jupiter and Venus near the Sun.
  The lagna and the horoscopes of the people are for a priest.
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
The settings are in `~/.config/nitya-panchang/settings.txt`;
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
York, 88 festival dates of 2026 and 2027, and 25 fast and puja times), with the lagnas of a
printed patro of Kathmandu, and with a published panchang over
2021 to 2034, checks the muhurat rules against its dates of 2026 and 2027, checks
every language and place, and drives the window. `SHOTS=folder` also saves
screenshots; with it, take a few languages at a time: `LANGS=hi,ta`.

## Code

| | |
| --- | --- |
| `src/astro.rs` | Angles of the Sun and Moon, and when they cross a boundary |
| `src/panchang.rs` | A day's panchang, and the rules for festivals |
| `src/eclipse.rs` | Eclipses, what a place sees of them, and sutak |
| `src/puja.rs` | When fasts are broken and pujas held |
| `src/names.rs` | When each festival is, and which name belongs to what |
| `src/muhurta.rs` | The rules for good days |
| `src/typed.rs` | Dates and times as people type them |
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
