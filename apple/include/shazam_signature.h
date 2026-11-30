#ifndef SHAZAM_SIGNATURE_H
#define SHAZAM_SIGNATURE_H

#include <stddef.h>
#include <stdint.h>

// Fingerprints 16 kHz mono PCM into the data URI Shazam accepts, or NULL. `sample_ms`
// receives the signature duration and may be NULL. Free the result with shazam_string_free.
char *shazam_signature_uri(const int16_t *samples, size_t count, uint32_t *sample_ms);

void shazam_string_free(char *value);

#endif
