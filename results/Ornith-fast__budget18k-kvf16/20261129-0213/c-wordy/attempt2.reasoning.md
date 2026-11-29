The error is clear: `errno` is undeclared because I didn't include `<errno.h>`. Let me fix that. I'll add `#include <errno.h>`.

Actually, since I'm not really using errno meaningfully, I could just remove the `errno = 0;` line. But it doesn't hurt to include the header. Let me just add the include to be safe, or remove the unused errno line. Since I'm not checking errno for overflow, I'll just remove the `errno = 0;` line to keep things clean. Actually, let me keep it simple and remove the errno usage since it's not needed.

Let me remove the `errno = 0;` line.