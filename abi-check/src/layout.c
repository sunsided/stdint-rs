/*
 * Reports size, alignment and signedness of the C types by name.
 *
 * Uses `sizeof` on the types themselves, so it is independent of the `*_MAX`
 * macros that the crate's own probe (`src/probe.c`) relies on.
 */

#include <stddef.h>
#include <stdint.h>
#include <string.h>

#ifndef _WIN32
#include <sys/types.h>
#define POSIX_TYPES(X) X(ssize_t)
#else
#define POSIX_TYPES(X)
#endif

#define TYPES(X) \
    X(int8_t) X(int16_t) X(int32_t) X(int64_t) \
    X(uint8_t) X(uint16_t) X(uint32_t) X(uint64_t) \
    X(int_fast8_t) X(int_fast16_t) X(int_fast32_t) X(int_fast64_t) \
    X(uint_fast8_t) X(uint_fast16_t) X(uint_fast32_t) X(uint_fast64_t) \
    X(int_least8_t) X(int_least16_t) X(int_least32_t) X(int_least64_t) \
    X(uint_least8_t) X(uint_least16_t) X(uint_least32_t) X(uint_least64_t) \
    X(intmax_t) X(uintmax_t) X(intptr_t) X(uintptr_t) X(size_t) \
    POSIX_TYPES(X)

/* The offset of `value` is the alignment of `type` (C99 has no `_Alignof`). */
#define ALIGN_STRUCT(type) struct align_##type { char pad; type value; };
TYPES(ALIGN_STRUCT)

struct layout {
    const char *name;
    size_t size;
    size_t align;
    int is_signed;
};

#define ROW(type) \
    { #type, sizeof(type), offsetof(struct align_##type, value), (type)-1 < (type)1 },
static const struct layout LAYOUTS[] = { TYPES(ROW) };

/* Returns 1 and fills the outputs if `name` is known, 0 otherwise. */
int abi_check_layout(const char *name, size_t *size, size_t *align, int *is_signed) {
    size_t i;
    for (i = 0; i < sizeof(LAYOUTS) / sizeof(LAYOUTS[0]); i++) {
        if (strcmp(LAYOUTS[i].name, name) == 0) {
            *size = LAYOUTS[i].size;
            *align = LAYOUTS[i].align;
            *is_signed = LAYOUTS[i].is_signed;
            return 1;
        }
    }
    return 0;
}
