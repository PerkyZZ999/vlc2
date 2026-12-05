# Derived states and motion (D-012)

Figma defines the rest state of each component. This document derives all other states. The derived states use only Theme tokens. If Figma adds state frames, the Figma frames replace the derived states.

## Rules
The derived states follow these rules:

- **Hover:** the background steps to `hoverBack` (bgA1). Icons and labels lift 40 % toward fg1 (`Theme.lift`). Accent surfaces lighten by 12 % (D-030). The bgA4 step of D-012 was too faint to see.
- **Pressed:** the background steps to `pressBack`, or to `accentDim` on accent surfaces. Icons shrink to 92 % and cards to 98 %. Knobs darken by 20 %.
- **Tooltip:** after 0.5 s, icon-only controls show their accessible name (`HoverTip`). The tooltip shows below the control, or above it where the window ends. A press hides the tooltip until the pointer leaves.
- **Appearing:** menus and dropdowns fade in and grow from 96 % (`PopupEnter`). Menus and dropdowns fade out faster (`PopupExit`). Player panels fade in and out. Tab underlines slide to the chosen tab in 200 ms.
- **Keyboard focus:** a 1 px `accentMain` ring shows only for keyboard focus (`visualFocus`). The app draws the ring 2 px outside filled controls and on the edge of transparent controls.
- **Disabled:** no design exists.
- **Motion:** `motionFast` is 120 ms, for color. `motionNormal` is 200 ms with ease-out cubic, for position. Both durations scale with the KDE animation speed (0 = off).

## Components
| Component | Figma | Derived states |
|---|---|---|
| Toggle | 536:1014 | hover: `bgA5` track; pressed: knob 20 % darker; focus ring; knob and label slide in 200 ms |
| IconButton (Icon Wrapper) | 177:98 | hover: `hoverBack` and lifted icon; pressed: `pressBack` and 92 % icon; focus ring; tooltip |
| PlayButton (play) | 848:1712 | hover: 12 % lighter; pressed: `accentDim` at 96 %; focus ring; tooltip; shows `pause` while the media plays |
| Current Time | 1904:7238 | hover and click come from Figma. While the user edits the time, Enter seeks to the typed time (`h:mm:ss`, `mm:ss` or seconds). Esc or focus loss cancels the edit |
| Duration | 1905:7312 | a click toggles the remaining time (Figma state=click) |
| TracksPanel | 491:1780 (video / audio / subtitles) | tabs and rows react to a click only. "Show Preferences" hover: `bgA4` and `fgA2`. A list longer than the 3 Figma rows scrolls. Long names elide |
| TextButton (dialog footer) | 6216:13614 | hover and pressed: `bgA1`; primary pressed: 20 % darker; disabled primary: the Figma luminosity gray at 50 % |
| InputField | 6216:13614 "Frame 86" | focused border: `accentDim`; accent caret |
| WaveformSeekBar (Controls, variant "music") | 491:1780 | the app resamples the bars from the decoded audio to the bar count that fits. Until the waveform is ready, the bar is empty (2 px dots) |
| Music layout | 4767:23726 | the cover, caption and gaps scale with the window in the Figma 1080p proportions |
| Sidebar item | 848:1996 | hover: `bgA1` behind the row. The selected section uses the Figma `-selected` icon |
| MediaCard | 970:2703 | hover: `pictureHover` veil and lifted name; files show an accent play button. Pressed: 98 %. A folder opens on 1 click. A file plays on a double click or on the play button |
| MediaCard without a thumbnail | 970:2703 "Frame 43" | Figma shows only cards with pictures. Folders, and files whose thumbnail is not ready, show a 48 px `folder` / `video` / `songs` icon in `fgA3` on the thumbnail backing color |
| Home shelves | 6261:15078 | the app hides a shelf without entries. If no play history exists, the app opens on the folder browser, not on an empty Home. The app draws watch progress on videos only (the Figma song covers have none). The app cuts off a shelf longer than the window and does not scroll it sideways |
| OptionList / OptionMenu (`option`) | 2107:5935 | hover and checked come from Figma. A row whose feature does not exist yet shows at 50 % opacity and does not react. If a menu does not fit, the app moves the menu into the window and the menu scrolls |
| MediaRow (`media`) | 2404:9167 | hover comes from Figma (bright name, "more" button). The playing file follows 970:3792 (accent name, play icon on a darkened picture). A file without a picture shows a 24 px kind icon |
| MiniPlayer | 970:3091 | hover is the Figma Variant3. The mini-player shows bottom-right whenever media plays (Figma shows both bottom corners). A double click opens the player. The folder and artist tags hide when unknown. The play icon becomes `pause` while the media plays |
| QueueList (Miniplayer "Queue") | 970:3180 | the playing entry is in the accent color. A clicked row gets a `bgA1` backing, and "remove" takes out that row. Lengths hide until known. In a short window, the list shrinks (never below 180 px) and scrolls |
| Playlists section | none (only the `playlist` row 2459:9352, the dialog and the context menu exist) | the app shows playlists with the folder card or row and the `playlist` icon. The user browses an open playlist like a folder under "Playlists ▸ name". "Add to Playlist" opens a second menu of the same rows, with the playlists and "New Playlist" |
| NewPlaylist | 6259:14954 | the box lists the chosen files by name. The dashed border turns `accentDim` while the user drags files over it. Save has the Figma disabled look until the playlist has a name |
| Settings rows | 999:5047 and the other "Settings - …" frames | an untouched row shows the value Figma draws, as the default. Category rows hover: `bgA4`. Buttons hover: `bgA1`. The slider thumb follows the pointer while pressed. Rows that Figma dims are disabled |
| Onboarding | 1899:3055, 1902:3670, 1902:6770 | Back shows on pages 2 and 3 (Figma: orange theme frame and shortcuts). Browse hover: `bgA1`. The preview is the real player screen at 55 %, and it follows the theme and accent as the user picks them |
| KeyboardShortcuts | 2437:14832 | a hotkey in recording shows "Press a key" with an `accentDim` border. Save has the Figma disabled look until something changes. The sections "Video", "Audio", "Subtitles" and "Application" continue the 2 Figma sections (VLC 3 hotkeys, D-065) |
| AddSubtitles | 1911:7545, 1919:8707, 1919:9278 | file rows hover: `bgA4`. A video without a matching file shows no link and no file. The path pill shows the last 4 folders |
| BrowserToolbar | 970:2703 "Frame 55" | back and forward show at 30 % opacity when no history exists (Figma shows forward that way). The search field shows text in `fg2` |
| SeekBar (Controls "Frame 21") | 491:1780 | the handle follows the pointer during a drag. On hover, the bar shows a marker and, in a bubble above, the time under the pointer (D-030) |
| VolumeMeter (volume) | 244:184 | the app interpolates the fill width between the 13 Figma variants |
| Volume icon | 42:356 | muted or 0 % → `close-none`, < 25 % → `close-low`, < 50 % → `close-medium`, else `volume-high` (Figma shows `volume-high` at 50 %) |

## Light theme (derived, D-016)
Figma has one light frame (Player - Light 2425:13624). The light theme uses the values of that frame unchanged:

- bars: 75 % #D5D5D5
- window: #E7E7E7
- wells: #DEDEDE
- selected: #D8BA9A
- dividers: #9B9B9B / #ACACAC
- icons and text: #2E2E2E / #6B6B6B / #969696 / #404040
- volume track: #888888
- accent: #E8851A
- logo: #C2711A

The light theme derives all other values from those frame values:

| Token | Dark | Light | Rule |
|---|---|---|---|
| fg1 | #EAEAEA | #161616 | strongest text: the darkest gray of the Figma light frame |
| fg2 | #C6C6C6 | #2E2E2E | the Figma light text gray |
| fgA1 | #969696 | #404040 | mirrored with fgA4 |
| fgA4 | #404040 | #969696 | mirrored with fgA1 (placeholders, faint icons) |
| fgA3 | #6B6B6B | #6B6B6B | mid gray, in both frames |
| bgA1 | #222222 | #C8C8C8 | hover / selected: 1 step darker than panels |
| bgA4 | #191919 | #D5D5D5 | panels, chips: the bar gray without its transparency |
| bgA5 | #151515 | #CFCFCF | search boxes |
| option, thumbnail, folder, row-thumbnail backs | | #CDCDCD, #CFCFCF, #D2D2D2, #BEBEBE | same order of steps as dark |
| well border, slider tick | | #BDBDBD, #BFB3A6 | visible on #DEDEDE |
| shadows (dropdown, mini-player) | 35 %, 38 % black | 20 % black | lighter on light |
| accent tint (presets other than orange) | accent 24 % over #090909 | accent 24 % over #DEDEDE | same rule over the light well |
| cueMark (subtitle timeline marks) | 14 % white | 14 % black | the same contrast step over the light well |

Not themed: the video area and thumbnails stay dark. In the light theme, the "add" marks of the New Playlist dialog (FG-B1 in Figma) are #C8C8C8.

## Settings search (derived, D-012)
Figma draws the search box only when it is empty. If the search box holds text, the page shows every row whose label contains the text. The page groups the rows under the category name, as a heading in the page's own heading style. Rows are 8 px apart, and groups are 20 px apart.

The title reads "Search Results" or "No Settings Found". No category shows as highlighted. If the user picks a category, the settings window clears the search.

## Playback panel (derived parts, D-012)
Figma draws the panel with every switch off, the sleep timer on "Off" and the speed at 1x. The derived parts are:

- The sleep timer options: Off, 15 / 30 / 45 minutes, 1 hour.
- When the sleep timer runs out, the sleep timer pauses the media.
- The speed snaps to 0.05 steps and shows as "1.5x".
- Since D-059, every row has a feature behind it.

## Subtitle timeline (derived, D-059)
Figma draws the "sub timeline" bar (3744:12361) once, zoomed in, with both times marked "*". The derived parts are:

- The bar shows while "Show Subtitle Timeline on Seekbar" is on and the selected subtitle track has cues. Otherwise the player screen shows the plain seek bar.
- The bar opens on 1 minute around the playing position. When the position leaves the shown span, the bar turns the page.
- "+" halves the span, down to 10 s.
- "-" doubles the span, up to the whole file. At the whole file, the labels drop the "*" and show the position and the length again.
- "<" and ">" move the span by half a span, until the next seek.
- As in Figma, the buttons of the bar have no hover state.

## Player: a file that cannot be played (derived, D-012)
Figma has no error state. If a file cannot play, the player screen shows these items in place of the picture, centered in the video frame:

- the `info` icon at 32 px in FG-A3
- "This file cannot be played" in 16 px Medium FG-2
- under that line, "name: reason" (the mpv message) in 14 px FG-A3, elided in the middle

When another file opens, the message goes away.

## Library beside the player: search (derived, D-012)
On a click, the search icon turns accent. A 230 x 32 search box replaces the item count. The search box is the field of the library toolbar: BG-A5, with 6 px corners. The list then shows the files of the section's kind whose name matches. A second click on the icon, or Escape, closes the search box.

## Library beside the player: grid (derived, D-012)
Figma draws only the list. Grid View uses the library cards in 2 columns of 160 px with a 17 px gap. The grid fills the same 337 px list.
Home headings stay full width above their cards. The app keeps the selected view, and the icon of the view button follows the selected view. List View is the view that Figma draws.

## Screens with no Figma frame (D-069)
The library sidebar collapses to the same 50 px icon rail as the library beside the player. A chevron at the bottom of the sidebar collapses the sidebar. While the sidebar is expanded, the chevron stays hidden until the pointer is over the sidebar. At rest, the screen therefore matches the Figma frame.

The Home heading opens Favorites. Favorites is the folder browser with the title Favorites, and it lists the marked files and playlists.

For a playlist, the Tree row in View Options groups the entries under their folder, with the library folder rows. A click on a folder row hides or shows the files of that folder.

## Geometry, Overlay and Advanced (D-070)
Figma draws the closed "Expand Settings" rows but not the opened sections. An opened section uses the same collapse header, labels and controls as Essential and Crop. Geometry repeats Flip, Rotate, Zoom and Aspect ratio. Overlay is a line of text and a position: Top, Center or Bottom. A tap on the line asks for the words. Advanced is a noise-reduction bar, off at the left.

## Keyboard focus (D-012)
`KeyTarget` adds Tab focus to controls built from shapes. A focused control shows the D-012 ring: 1 px Accent/Main, 2 px outside the control, with corners 2 px rounder than the control corners. A click does not give focus, so the ring appears only from the keyboard. Return, Enter and Space do what a click does.

The seek bars (the player's, the music waveform and the mini-player's) and the volume meter also take Tab focus. On a seek bar, Left and Right move by the short skip, and Up and Down still change the volume. On the volume meter, all 4 arrows move by the volume step. While the player is muted, the wedge stays empty, and the arrows change the level underneath.
