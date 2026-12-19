// SPDX-License-Identifier: GPL-2.0-or-later
// One TIS operation per process. Do not trust a cached property list after
// enabling or selecting a source. Only inspect the requested tKey bundle.
#include <Carbon/Carbon.h>
#include <stdio.h>
#include <stdbool.h>
#include <string.h>

static int flag(TISInputSourceRef source, CFStringRef key) {
    CFTypeRef value = TISGetInputSourceProperty(source, key);
    return value && CFEqual(value, kCFBooleanTrue);
}

static int perform(const char *command, TISInputSourceRef source) {
    int enabled = flag(source, kTISPropertyInputSourceIsEnabled);
    int selected = flag(source, kTISPropertyInputSourceIsSelected);
    int selectable = flag(source, kTISPropertyInputSourceIsSelectCapable);
    int canEnable = flag(source, kTISPropertyInputSourceIsEnableCapable);
    printf("enabled=%d selected=%d selectable=%d enableCapable=%d\n",
           enabled, selected, selectable, canEnable);
    if (!strcmp(command,"status"))
        return !enabled ? 3 : !selectable ? 4 : !selected ? 5 : 0;
    OSStatus result;
    if (!strcmp(command,"enable")) {
        if (enabled) return 0;
        if (!canEnable) return 3;
        result = TISEnableInputSource(source);
    } else if (!strcmp(command,"select")) {
        if (!enabled) return 3;
        if (!selectable) return 4;
        if (selected) return 0;
        result = TISSelectInputSource(source);
    } else return 1;
    printf("%s OSStatus=%d\n", command, (int)result);
    return result == noErr ? 0 : 1;
}

int tkey_source(const char *command, const char *target) {
    if (!strcmp(command,"register")) {
        CFURLRef url = CFURLCreateFromFileSystemRepresentation(NULL,
            (const UInt8 *)target, strlen(target), true);
        if (!url) return 1;
        OSStatus result = TISRegisterInputSource(url);
        CFRelease(url);
        printf("register OSStatus=%d\n", (int)result);
        return result == noErr ? 0 : 1;
    }
    CFStringRef identifier = CFStringCreateWithCString(NULL, target, kCFStringEncodingUTF8);
    if (!identifier) return 1;
    const void *keys[] = {kTISPropertyBundleID, kTISPropertyInputSourceID};
    const void *values[] = {identifier, identifier};
    CFDictionaryRef filter = CFDictionaryCreate(NULL, keys, values, 2,
        &kCFTypeDictionaryKeyCallBacks, &kCFTypeDictionaryValueCallBacks);
    CFRelease(identifier);
    if (!filter) return 1;
    CFArrayRef list = TISCreateInputSourceList(filter, true);
    CFRelease(filter);
    if (!list) {
        // Some TIS versions return NULL for a filter with no matches.
        // Only report absence if the input-source service itself responds.
        CFArrayRef all = TISCreateInputSourceList(NULL, true);
        if (!all) {
            fprintf(stderr,"TISCreateInputSourceList unavailable\n");
            return 1;
        }
        CFRelease(all);
        printf("matchingSources=0\n");
        return 2;
    }
    CFIndex count = CFArrayGetCount(list);
    int result = 2;
    if (count == 1) {
        result = perform(command, (TISInputSourceRef)CFArrayGetValueAtIndex(list,0));
    } else {
        printf("matchingSources=%ld\n", (long)count);
    }
    CFRelease(list);
    return result;
}

#ifndef TKEY_BUNDLED_TIS
int main(int argc, char **argv) {
    if (argc != 3) return 1;
    return tkey_source(argv[1], argv[2]);
}
#endif
