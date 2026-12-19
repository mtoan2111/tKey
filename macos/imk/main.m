// SPDX-License-Identifier: GPL-2.0-or-later
#import <Cocoa/Cocoa.h>
#import <Carbon/Carbon.h>
#include <ctype.h>
#include <string.h>
#import <InputMethodKit/InputMethodKit.h>
#import "../../native/session.h"

// A controller belongs to one IMK conversation. Commit corrections with an
// explicit replacementRange. No accessibility, pasteboard or synthetic keys.
@interface TKeyController : IMKInputController
@end

@implementation TKeyController {
    TK9Session *_word;
    TKSource *_source;
    NSUInteger _end;
    NSUInteger _generation;
    BOOL _editing;
}

- (void)forget {
    ++_generation;
    tk9_reset(_word);
    _end = NSNotFound;
}
- (void)dealloc { tk_source_stop(_source); tk9_free(_word); }
- (void)activateServer:(id)sender {
    [self forget];
    [super activateServer:sender];
    if (!_source) {
        BOOL vni = [[NSBundle.mainBundle objectForInfoDictionaryKey:@"TKeyVNI"] boolValue];
        _source = tk_source_start(vni, 0);
    }
}
- (void)deactivateServer:(id)sender {
    [self forget];
    tk_source_stop(_source);
    _source = NULL;
    [super deactivateServer:sender];
}
- (void)commitComposition:(id)sender { [self forget]; }
- (NSUInteger)recognizedEvents:(id)sender { return NSEventMaskKeyDown; }

- (BOOL)current:(id<IMKTextInput>)client generation:(NSUInteger)epoch {
    return _generation == epoch && !IsSecureEventInputEnabled() && client == [self client]
        && tk_source_allowed(_source);
}

// Read only a bounded neighborhood, including the right boundary where
// available. A denied read cannot be interpreted as an empty document.
- (BOOL)read:(id<IMKTextInput>)client selection:(NSRange)caret
        left:(uint16_t *)buffer length:(NSUInteger)n right:(uint16_t *)right {
    if (IsSecureEventInputEnabled() || !NSEqualRanges([client selectedRange],caret)
        || [client markedRange].length) return NO;
    NSInteger total = [client length];
    if (total < 0 || total == NSNotFound || (NSUInteger)total < caret.location) return NO;
    if (n) {
        NSRange range = NSMakeRange(caret.location - n, n);
        NSAttributedString *text = [client attributedSubstringFromRange:range];
        if (!text || text.length != n) return NO;
        [text.string getCharacters:buffer range:NSMakeRange(0,n)];
    }
    *right = 0;
    if ((NSUInteger)total > caret.location) {
        NSAttributedString *after =
            [client attributedSubstringFromRange:NSMakeRange(caret.location,1)];
        if (after.length != 1 || !(*right = [after.string characterAtIndex:0])) return NO;
    }
    if ([client length] != total) return NO;
    return NSEqualRanges([client selectedRange],caret) && ![client markedRange].length;
}

- (BOOL)handleEvent:(NSEvent *)event client:(id)sender {
    if (!tk_source_allowed(_source) || _editing || event.type != NSEventTypeKeyDown || !sender ||
        IsSecureEventInputEnabled() ||
        (event.modifierFlags & (NSEventModifierFlagOption | NSEventModifierFlagCommand |
                                NSEventModifierFlagControl | NSEventModifierFlagFunction))) {
        [self forget]; return NO;
    }
    // Repeats may have started in gameplay, before this source was
    // allowed to handle text. Preserve the physical key and backspace.
    if (event.isARepeat && event.keyCode != kVK_Delete) { [self forget]; return NO; }
    NSString *characters = event.characters;
    uint32_t code = event.keyCode == kVK_Delete ? 8 :
        (characters.length == 1 ? [characters characterAtIndex:0] : 0);
    if (!(code == 8 || (code < 128 && isalnum((int)code)))) {
        [self forget]; return NO;
    }
    if (!_word) {
        _word = tk9_new([[[NSBundle mainBundle] objectForInfoDictionaryKey:@"TKeyVNI"] boolValue]);
        _end = NSNotFound;
    }
    id<IMKTextInput> client = sender;
    BOOL sent = NO;
    _editing = YES;
    @try {
        if (![self current:client generation:_generation]) { [self forget]; return NO; }
        NSUInteger epoch = _generation;
        NSRange caret = [client selectedRange];
        if (caret.location == NSNotFound || caret.length || caret.location > NSIntegerMax - TK9_CAP) {
            [self forget]; return NO;
        }
        if (_end != NSNotFound && _end != caret.location) tk9_reset(_word);
        NSUInteger n = MIN(caret.location, TK9_LEFT);
        uint16_t context[TK9_CAP] = {0}, check[TK9_CAP] = {0}, right, next;
        if (![self read:client selection:caret left:context length:n right:&right]
            || ![self current:client generation:epoch]) {
            [self forget]; return NO;
        }
        TK9Change edit = {0};
        if (!tk9_plan(_word,code,context,n,right,&edit)) {
            _end = code == 8 ? (caret.location ? caret.location - 1 : 0) : caret.location + 1;
            return NO;
        }
        if (edit.erase > n || edit.count > TK9_CAP ||
            ![self read:client selection:caret left:check length:n right:&next] ||
            next != right || memcmp(context,check,n*sizeof(uint16_t)) ||
            ![self current:client generation:epoch]) {
            [self forget]; return NO;
        }
        NSRange target = NSMakeRange(caret.location - edit.erase,edit.erase);
        NSString *text = [NSString stringWithCharacters:edit.text length:edit.count];
        _end = target.location + edit.count;
        sent = YES;
        [client insertText:text replacementRange:target];
        // Never replay on a late exception or a client that ignored the range.
        if (![self current:client generation:epoch] ||
            !NSEqualRanges([client selectedRange],NSMakeRange(_end,0))) [self forget];
        return YES;
    } @catch (NSException *exception) {
        [self forget]; return sent;
    } @finally {
        _editing = NO;
    }
}
@end

extern int tkey_source(const char *command, const char *target);

int main(int argc, char **argv) {
    @autoreleasepool {
        [NSApplication sharedApplication];
        NSBundle *bundle = NSBundle.mainBundle;
        // An explicit setup invocation runs as the installed, signed app.
        // Never act on another bundle or enable anything on normal launch.
        if (argc == 3 && !strcmp(argv[1], "--tkey-source")) {
            const char *action = argv[2];
            if (strcmp(action, "register") && strcmp(action, "enable") &&
                strcmp(action, "select")) return 1;
            NSString *sourceID = [bundle objectForInfoDictionaryKey:@"TISInputSourceID"];
            if (!sourceID.length || ![sourceID isEqual:bundle.bundleIdentifier]) return 1;
            const char *target = !strcmp(action, "register")
                ? bundle.bundlePath.fileSystemRepresentation : sourceID.UTF8String;
            return target ? tkey_source(action, target) : 1;
        }
        __attribute__((objc_precise_lifetime)) IMKServer *server =
            [[IMKServer alloc] initWithName:[bundle objectForInfoDictionaryKey:@"InputMethodConnectionName"]
                           bundleIdentifier:bundle.bundleIdentifier];
        if (!server) return 1;
        [NSApp run];
    }
    return 0;
}
