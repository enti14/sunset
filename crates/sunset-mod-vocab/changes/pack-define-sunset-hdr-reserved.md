# Pack defines: Sunset's HDR names are reserved

`PackBinding::validate_syntax` now refuses a pack define named `SUNSET_HDR` or `SUNSET_HDR_TONEMAP_PACK`, as it
refuses `GL_` names. The game defines them for a `shaders/` pack only when it serves Sunset's HDR extension to it, so
a mod can't make a pack take its HDR path on a frame that wasn't made for it.
