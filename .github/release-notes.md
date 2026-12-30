## Before you update from 0.16.0 or earlier

**Older versions cannot open the updated library.** On the first start,
the application saves a backup next to `library.db` before it updates
the database. For an update from 0.16.0, the name of the backup starts
with `library.db.bak-12`. Keep that file if you plan to go back to an
older version. It does not include changes you make after the update.

## Changes in 0.17.0

- Steam Family works with the current Steam store. Synchronise once to get
  play dates for borrowed games.
- "Lately on Steam" shows the five games you played most recently. Each
  cover tells you if you own the game, borrowed it or have it in Review.
- The Linux AppImage uses the WebKitGTK and network libraries of your
  distribution to sign in to stores.
- You can select English or Spanish in Utilities.
- Windows now has an MSI installer.

## Downloads

- **Windows**: the file that ends in `_x64-setup.exe`. The `.msi` is the same application for an installation managed by an administrator.
- **Linux**: the file that ends in `.AppImage`. Install WebKitGTK 4.1 from your distribution, make the file executable (`chmod +x`) and start it. The `.deb` is for the package manager of your distribution.
- **macOS**: the file that ends in `.dmg`.
