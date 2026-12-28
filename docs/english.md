# Gõ Việt Portable for Windows x64

[Tiếng Việt](../README.md) · **[Download GoViet.exe](https://github.com/btanh258/GoViet/releases/latest/download/GoViet.exe)** · [Portable ZIP with guides](https://github.com/btanh258/GoViet/releases/download/v2.1.6/GoViet-2.1.6-Portable.zip) · [Release notes](https://github.com/btanh258/GoViet/releases/latest)

Type Vietnamese with Telex or VNI in Windows apps. Gõ Việt runs from a single executable and processes text locally.

## Start typing

1. Save `GoViet.exe` in a folder you can write to and run it. If you downloaded the ZIP, extract it first.
2. To switch the interface to English, open **Cài đặt → Giao diện → Ngôn ngữ** and choose **English**. This leaves your typing mode unchanged.
3. Open **Type**, choose **Telex** or **VNI**, select **Vietnamese** and turn on **Typing** to type outside the app.
4. Open Notepad. Type `Tieengs Vieetj` in Telex or `Tie61ng Vie65t` in VNI. Both produce **Tiếng Việt**. For VNI, use the number row above the letters.

If accents are missing, press **Win + Space** and choose **ENG (US)**. Check that the tray icon shows **V** and pause other input tools. Enabling Typing requests ENG (US) for the current session and leaves the Windows default keyboard unchanged.

## What’s new in 2.1.6

- **Keep typing through repeated focus notifications.** Windows can report the same editor again between keystrokes. Gõ Việt checks the editor and the text just before the caret in the background so you can finish a word such as `tiengse` → `tiếng` in Telex.
- **Start fresh in a different field.** Switching fields or moving the caret clears the unfinished word. If verification is late or inconclusive, Gõ Việt discards the old context to avoid inserting stray letters.
- **Free memory while in the tray.** After ten seconds in the tray, Gõ Việt releases inactive pages while preserving the draft and unsaved edits. A temporary process exits when the update check finishes.

[View the tray menu](themes.md#menu-và-biểu-tượng-ở-khay) · [Compare all six themes at four icon sizes](tray.png)

### Typing file names with Telex

Type **`exxe`** to get **`exe`** in Telex, even with joined typing turned off. The second `x` cancels the tilde and inserts a literal x. The final `e` now leaves it intact. Try `file.exxe` → `file.exe` or `taxxi` → `taxi`. Gõ Việt handles all five tone keys and preserves double consonants in common words such as `office`, `error` and `password`. With the default shortcuts, press **Esc** before the space to restore your original keystrokes.

### Seasonal themes

All six light and dark themes carry through to the tray menu, scrollbars and delete buttons. The theme and language selectors show your current choices. Switching between Vietnamese and English or between Telex and VNI leaves the draft area untouched. Hiding the window stops hover animations and frees drawing buffers.

### Context-aware typing

With automatic accents enabled, Gõ Việt can turn `mua may tinh` into **mua máy tính** while preserving **đường may tinh tế**. Press Backspace right after Space to undo a conversion.

All 176 default tests passed in both Debug and Release on Windows x64. [Test coverage and limitations (Vietnamese)](../TESTING.md#kiểm-thử-bản-216)

## Daily use

For restoring keystrokes and removing accent layers, use the defaults or an available F1–F12 key. Older Ctrl or Alt combinations for these two actions work inside Gõ Việt only. In other apps, use Esc and Backspace.

| Action | How |
| --- | --- |
| Switch between Vietnamese and English | Press **Alt + Z** by default or click the **V/E** tray icon |
| Keep typing with the window closed | Click **X** to hide the window. Double-click the tray icon to reopen it |
| Edit a word | In a supported field, click inside `Ảnh` and press `s` in Telex or `1` in VNI to get `Ánh` |
| Undo conversion | Backspace removes accent layers. Esc restores the original keystrokes of the current word |
| Rename a file | After F2, Esc restores converted keys first. Press Esc again to cancel the rename. If nothing was converted, one Esc cancels |
| See help or change shortcuts | Press F1 for **Guide** or open **Shortcuts** |
| Stop typing and exit | Right-click the tray icon and choose **Exit Gõ Việt** |

In **Type**, the keyboard icon opens **Typing options** and the computer icon opens **System**. Start at sign-in and administrator access are optional. Elevated windows may require Gõ Việt to run at the same privilege level.

In VNI, type `O6 A1` followed by Space for “Ô A1”. Standalone `A1` still gives “Á”. Type `A11` for the code A1 elsewhere.

Automatic accents preserve phrases such as `trên ban công` and `đường may tinh tế`. Unaccented input such as `tren ban` can still become `trên bàn`.

In Telex, type `theem theme` followed by Space for `thêm theme`. Type `theem theem` for `thêm thêm`. Press Backspace immediately after Space to undo the change.

Finish typing a file name or email address such as test_case.docx or test+dev@example.com, then press Space. For ambiguous words, press Esc before the space to keep the original keys. Codes are preserved in “giấy A4” (VNI) and “ô AX8” (Telex).

In **Expansions**, enable the feature and choose **+ Add**. Set the shortcut to `dc` and the replacement to `được`, then choose **Apply**. Type `dc` followed by Space, punctuation or Enter to expand it. Export saves the full table as UTF-8 text. Import replaces the table after confirmation. [Sample file](../dist/Go-tat-mau.txt)

## Appearance

**Settings → Appearance → Theme** lets you choose a fixed theme or keep **Seasonal**. The theme changes every two months starting January 1, using your computer’s local date. Choose light, dark or system colors independently. The illustration fills the empty editor. As you type, it softens below your text and leaves each line clear. [See a two-line draft](draft.png).

![Appearance settings in English](settings-en.png)

[See all six themes, tray icons and menus](themes.md)

## Updates and data

- **Update** from the tray menu checks GitHub for a newer release and verifies the executable against its SHA-256 digest. [Checksums for the latest release](https://github.com/btanh258/GoViet/releases/latest/download/SHA256SUMS.sha256)
- **Settings → Data and updates → Back up all** creates `GoViet.gvbackup` with preferences, shortcuts and expansions. Save your draft separately. Copy the backup and `GoViet.exe` to a new PC and choose **Restore** there.
- Automatic backup is off by default. When enabled, it replaces the same file after changes and before updates. The backup is **unencrypted**. Keep it in a private folder. Restore also accepts older `.gvbackup` filenames.
- Preferences are stored under `HKCU\Software\GoViet`. To edit an existing word or verify an unfinished word after a repeated focus notification, Gõ Việt may read nearby text through Windows accessibility APIs. This happens locally without using the clipboard. If a field does not support this, select the word and retype it.
- To remove Gõ Việt, turn off **Start at sign-in**. Use **Reset settings** if you also want to clear preferences, shortcuts and expansions. Exit from the tray, then delete the executable.

[Plain text guide](../dist/Guide-English.txt) · [Data credits and licenses](../dist/Nguon-du-lieu.txt) · [Report an issue](https://github.com/btanh258/GoViet/issues/new)
