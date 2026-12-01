// AppKit controls for the macOS release check. Linked only into its scratch executable.
// Like Makepad's hal/tests/close_source.rs, address only this process and its own event loop.
#import <AppKit/AppKit.h>

static NSString *root;
static NSString *request;
static NSSavePanel *active;
static NSTimeInterval appeared;
extern void solid_check_picker_reply(const char *name, bool save);

static void quitControl(NSString *command) {
    if ([command isEqualToString:@"close"]) {
        for (NSWindow *window in NSApp.windows) {
            NSButton *close = [window standardWindowButton:NSWindowCloseButton];
            if (close && ![window isKindOfClass:NSPanel.class] && (window.styleMask & NSWindowStyleMaskClosable)) {
                fprintf(stderr, "check: press AppKit close button\n");
                [close performClick:nil];
                return;
            }
        }
    } else if ([command isEqualToString:@"cmd-q"]) {
        NSWindow *window = nil;
        for (NSWindow *candidate in NSApp.windows)
            if ([candidate standardWindowButton:NSWindowCloseButton] && ![candidate isKindOfClass:NSPanel.class])
                window = candidate;
        if (!window) return;
        NSEvent *event = [NSEvent keyEventWithType:NSEventTypeKeyDown location:NSZeroPoint
            modifierFlags:NSEventModifierFlagCommand timestamp:NSProcessInfo.processInfo.systemUptime
            windowNumber:window.windowNumber context:nil characters:@"q" charactersIgnoringModifiers:@"q"
            isARepeat:NO keyCode:12];
        fprintf(stderr, "check: post Command-Q to AppKit\n");
        [NSApp postEvent:event atStart:NO];
        return;
    } else if ([command isEqualToString:@"menu"]) {
        NSMenu *menu = [NSApp.mainMenu itemAtIndex:0].submenu;
        for (NSMenuItem *item in menu.itemArray) {
            if (item.action == @selector(terminate:) && item.enabled) {
                fprintf(stderr, "check: perform menu item %s\n", item.title.UTF8String);
                [menu performActionForItemAtIndex:[menu indexOfItem:item]];
                return;
            }
        }
    }
    fprintf(stderr, "check: requested AppKit control unavailable\n");
}

static void tick(void) {
    NSString *commandFile = [root stringByAppendingPathComponent:@"control"];
    NSString *command = [NSString stringWithContentsOfFile:commandFile encoding:NSUTF8StringEncoding error:NULL];
    if (command) {
        [[NSFileManager defaultManager] removeItemAtPath:commandFile error:NULL];
        request = command;
        if ([@[@"close", @"cmd-q", @"menu"] containsObject:command]) {
            request = nil;
            quitControl(command);
            return;
        }
    }
    NSSavePanel *panel = nil;
    for (NSWindow *window in NSApp.windows)
        if ([window isKindOfClass:NSSavePanel.class] && (window.isVisible || window == NSApp.modalWindow))
            panel = (NSSavePanel *)window;
    if (!panel) {
        if (active) {
            fprintf(stderr, "check: panel gone\n");
            active = nil;
            request = nil;
        }
        return;
    }
    NSTimeInterval now = NSProcessInfo.processInfo.systemUptime;
    if (panel != active) {
        active = panel;
        appeared = now;
        fprintf(stderr, "check: panel %s (%s)\n", panel.className.UTF8String, panel.message.UTF8String);
        if (request && ![request isEqualToString:@"cancel"]) {
            // The file controls live in Apple's panel service. Exercise the same
            // response as a hosted picker separately from AppKit's real Cancel.
            fprintf(stderr, "check: substitute picker result %s\n", request.UTF8String);
            solid_check_picker_reply(request.UTF8String, ![panel isKindOfClass:NSOpenPanel.class]);
        } else {
            [panel cancel:nil];
        }
        return;
    }
    if (now - appeared > 0.35) [panel cancel:nil];
}

__attribute__((constructor)) static void startDriver(void) {
    const char *path = getenv("SOLID_DIALOG_CHECK_DIR");
    if (!path) return;
    @autoreleasepool {
        root = [[NSString alloc] initWithUTF8String:path];
        NSTimer *timer = [NSTimer timerWithTimeInterval:0.05 repeats:YES block:^(NSTimer *t) { tick(); }];
        for (NSString *mode in @[NSDefaultRunLoopMode, NSModalPanelRunLoopMode, NSEventTrackingRunLoopMode])
            [[NSRunLoop mainRunLoop] addTimer:timer forMode:mode];
    }
}
