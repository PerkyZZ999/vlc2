# Derived states and motion (D-012)

Figma defines the rest state of each component. Everything below is derived, uses only Theme tokens, and yields to Figma if state frames are added.

## Rules
- **Hover:** background steps to `hoverBack` (bgA1) and icons and labels lift 40 % toward fg1 (`Theme.lift`); accent surfaces lighten by 12 % (D-030; D-012's bgA4 step was too faint to see).
- **Pressed:** `pressBack`, or `accentDim` on accent surfaces; icons shrink to 92 %, cards to 98 %; knobs darken by 20 %.
- **Tooltip:** icon-only controls show their accessible name after 0.5 s (`HoverTip`), below them or above where the window ends; a press hides it until the pointer leaves.
- **Appearing:** menus and dropdowns fade in while growing from 96 % (`PopupEnter`) and fade out faster (`PopupExit`); player panels fade in and out; tab underlines slide to the chosen tab (200 ms).
- **Keyboard focus:** 1 px `accentMain` ring, shown only for keyboard focus (`visualFocus`), drawn 2 px outside filled controls and on the edge of transparent ones.
- **Disabled:** not designed yet.
- **Motion:** `motionFast` 120 ms for colour, `motionNormal` 200 ms with ease-out cubic for position; both scale with KDE's animation speed (0 = off).

## Components
| Component | Figma | Derived states |
|---|---|---|
| Toggle | 536:1014 | hover (`bgA5` track), pressed (knob 20 % darker), focus ring, knob/label slide 200 ms |
| IconButton (Icon Wrapper) | 177:98 | hover `hoverBack` + lifted icon, pressed `pressBack` + 92 % icon, focus ring, tooltip |
| PlayButton (play) | 848:1712 | hover 12 % lighter, pressed `accentDim` at 96 %, focus ring, tooltip; shows `pause` while playing |
| Current Time | 1904:7238 | hover and click are Figma's; while editing, Enter seeks to the typed time (`h:mm:ss`, `mm:ss` or seconds), Esc or focus loss cancels |
| Duration | 1905:7312 | click toggles the remaining time (Figma state=click) |
| TracksPanel | 491:1780 (video / audio / subtitles) | tabs and rows react to click only; "Show Preferences" hover `bgA4` + `fgA2`; lists scroll when longer than Figma's three rows; long names elide |
| TextButton (dialog footer) | 6216:13614 | hover/pressed `bgA1`; primary pressed 20 % darker; disabled primary is Figma's luminosity grey at 50 % |
| InputField | 6216:13614 "Frame 86" | focused border `accentDim`; accent caret |
| WaveformSeekBar (Controls, variant "music") | 491:1780 | bars resampled from the decoded audio to the bar count that fits; empty (2 px dots) until the waveform is ready |
| Music layout | 4767:23726 | cover, caption and gaps scale with the window in Figma's 1080p proportions |
| Sidebar item | 848:1996 | hover `bgA1` behind the row; the selected section uses Figma's `-selected` icon |
| MediaCard | 970:2703 | hover: `pictureHover` veil, lifted name, files show an accent play button; pressed 98 %; folders open on one click, files play on a double click or the play button |
| MediaCard without a thumbnail | 970:2703 "Frame 43" | Figma only shows cards with pictures; folders, and files whose thumbnail is not ready, show a 48 px `folder` / `video` / `songs` icon in `fgA3` on the thumbnail backing colour |
| Home shelves | 6261:15078 | a shelf without entries is hidden; with no play history at all the app opens on the folder browser instead of an empty Home; watch progress is drawn on videos only (Figma's song covers have none); a shelf longer than the window is cut off, not scrolled sideways |
| OptionList / OptionMenu (`option`) | 2107:5935 | hover and checked are Figma's; rows whose feature does not exist yet are at 50 % opacity and do not react; a menu that does not fit is moved into the window and scrolls |
| MediaRow (`media`) | 2404:9167 | hover is Figma's (bright name, "more" button); the playing file follows 970:3792 (accent name, play icon on a darkened picture); files without a picture show a 24 px kind icon |
| MiniPlayer | 970:3091 | hover is Figma's Variant3; shown bottom-right whenever something plays (Figma shows both bottom corners); double-click opens the player; the folder and artist tags are hidden when unknown; the play icon becomes `pause` while playing |
| QueueList (Miniplayer "Queue") | 970:3180 | the playing entry is in the accent colour; a clicked row gets a `bgA1` backing and is what "remove" takes out; lengths are hidden until known; in a short window the list shrinks (never below 180 px) and scrolls |
| Playlists section | none (only the `playlist` row 2459:9352, the dialog and the context menu exist) | playlists are shown with the folder card / row and the `playlist` icon; an open playlist is browsed like a folder under "Playlists ▸ name"; "Add to Playlist" opens a second menu of the same rows listing the playlists and "New Playlist" |
| NewPlaylist | 6259:14954 | chosen files are listed by name inside the box; the dashed border turns `accentDim` while files are dragged over it; Save is Figma's disabled look until there is a name |
| Settings rows | 999:5047 and the other "Settings - …" frames | untouched rows show the value Figma draws (taken as the default); category rows hover `bgA4`; buttons hover `bgA1`; the slider thumb follows the pointer while pressed; rows Figma dims are disabled |
| Onboarding | 1899:3055, 1902:3670, 1902:6770 | Back is shown on pages 2 and 3 (Figma: orange theme frame and shortcuts); Browse hovers `bgA1`; the preview is the real player screen at 55 % and follows the theme and accent as they are picked |
| KeyboardShortcuts | 2437:14832 | a hotkey being recorded shows "Press a key" with an `accentDim` border; Save is Figma's disabled look until something changed; sections "Video", "Audio", "Subtitles" and "Application" continue Figma's two (VLC 3's hotkeys, D-065) |
| AddSubtitles | 1911:7545, 1919:8707, 1919:9278 | file rows hover `bgA4`; a video without a matching file shows no link and no file; the path pill shows the last four folders |
| BrowserToolbar | 970:2703 "Frame 55" | back/forward at 30 % opacity when there is no history (Figma shows forward that way); search field takes text in `fg2` |
| SeekBar (Controls "Frame 21") | 491:1780 | handle follows the pointer while dragging; hovering shows a marker and the time under the pointer in a bubble above (D-030) |
| VolumeMeter (volume) | 244:184 | fill width interpolated between the 13 Figma variants |
| Volume icon | 42:356 | muted or 0 % → `close-none`, < 25 % → `close-low`, < 50 % → `close-medium`, else `volume-high` (Figma shows `volume-high` at 50 %) |

## Light theme (derived, D-016)
Figma has one light frame (Player - Light 2425:13624). Its values are used as they are: bars 75 % #D5D5D5, window #E7E7E7, wells #DEDEDE, selected #D8BA9A, dividers #9B9B9B / #ACACAC, icons and text #2E2E2E / #6B6B6B / #969696 / #404040, volume track #888888, accent #E8851A, logo #C2711A.

Derived for everything else, from those greys:

| Token | Dark | Light | Rule |
|---|---|---|---|
| fg1 | #EAEAEA | #161616 | strongest text: Figma's darkest light-frame grey |
| fg2 | #C6C6C6 | #2E2E2E | Figma's light text grey |
| fgA1 | #969696 | #404040 | mirrored with fgA4 |
| fgA4 | #404040 | #969696 | mirrored with fgA1 (placeholders, faint icons) |
| fgA3 | #6B6B6B | #6B6B6B | mid grey, in both frames |
| bgA1 | #222222 | #C8C8C8 | hover / selected: one step darker than panels |
| bgA4 | #191919 | #D5D5D5 | panels, chips: the bar grey without its transparency |
| bgA5 | #151515 | #CFCFCF | search boxes |
| option, thumbnail, folder, row-thumbnail backs | | #CDCDCD, #CFCFCF, #D2D2D2, #BEBEBE | same order of steps as dark |
| well border, slider tick | | #BDBDBD, #BFB3A6 | visible on #DEDEDE |
| shadows (dropdown, mini-player) | 35 %, 38 % black | 20 % black | lighter on light |
| accent tint (presets other than orange) | accent 24 % over #090909 | accent 24 % over #DEDEDE | same rule over the light well |
| cueMark (subtitle timeline marks) | 14 % white | 14 % black | the same contrast step over the light well |

Not themed: the video area and thumbnails stay dark. The "add" marks of the New Playlist dialog (FG-B1 in Figma) are #C8C8C8 in light.

## Settings search (derived, D-012)
Figma draws the search box only empty. With text in it the page shows every row whose label contains the text, grouped under the category's name as a heading (the page's own heading style), rows 8 px apart, groups 20 px; the title reads "Search Results" or "No Settings Found"; no category is highlighted. Picking a category clears the search.

## Playback panel (derived parts, D-012)
Figma draws the panel with every switch off, the sleep timer on "Off" and the speed at 1x. Derived: the sleep timer's choices (Off, 15 / 30 / 45 minutes, 1 hour) and that it pauses playback; the speed snaps to 0.05 steps and shows as "1.5x"; every row has a feature behind it since D-059.

## Subtitle timeline (derived, D-059)
Figma draws the "sub timeline" bar (3744:12361) once, zoomed in, both times marked "*". Derived: it shows while "Show Subtitle Timeline on Seekbar" is on and the selected subtitle track has cues; otherwise the plain seek bar. It opens on one minute around the playing position and turns the page when the position leaves it; "+" halves the span (down to 10 s), "-" doubles it up to the whole file, where the labels drop the "*" and show the position and the length again; "<" and ">" move by half a span until the next seek. Its buttons have no hover state, as in Figma.

## Player: a file that cannot be played (derived, D-012)
Figma has no error state. In place of the picture, centred in the video frame: the `info` icon at 32 px in FG-A3, "This file cannot be played" in 16 px Medium FG-2, and under it "name: reason" (mpv's message) in 14 px FG-A3, elided in the middle. It goes away when another file opens.

## Library beside the player: search (derived, D-012)
The search icon turns accent and a 230 x 32 search box (BG-A5, 6 px corners, the library toolbar's field) replaces the item count; the list then shows the files whose name matches, of the section's kind. The icon again, or Escape, closes it.

## Library beside the player: grid (derived, D-012)
Figma draws only the list. Grid View uses the library's cards in two columns of 160 px, with 17 px between them, in the same 337 px list. Home headings stay full width above their cards. The choice is kept, and the view button's icon follows it. List View is the one Figma draws.

## Screens with no Figma frame (D-069)
The library sidebar collapses to the same 50 px icon rail as the library beside the player. A chevron at the bottom does it; while the sidebar is expanded the chevron stays hidden until the pointer is over the sidebar, so the Figma frame is unchanged at rest. Favorites, opened from the Home heading, is the folder browser with the title Favorites and the marked files and playlists. A playlist's Tree row in View Options groups its entries under their folder, using the library's folder rows; a click on the folder hides or shows its files.

## Geometry, Overlay and Advanced (D-070)
Figma draws the closed "Expand Settings" rows and not the opened sections. Opened, they use the same collapse header, labels and controls as Essential and Crop. Geometry repeats Flip, Rotate, Zoom and Aspect ratio. Overlay is a line of text (a tap asks for the words) and Top, Center or Bottom. Advanced is a noise-reduction bar, off at the left.

## Keyboard focus (D-012)
`KeyTarget` adds Tab focus to controls built from shapes; while focused they show the D-012 ring: 1 px Accent/Main, 2 px outside the control, corners 2 px rounder than the control's. Clicking does not give focus, so the ring only appears from the keyboard. Return, Enter and Space do what a click does. The seek bars (the player's, the music waveform and the mini-player's) and the volume meter take Tab too. Left and Right move a seek bar by the short skip; Up and Down still change the volume. All four arrows move the volume meter by the volume step. While muted the wedge stays empty, and the arrows change the level underneath.
