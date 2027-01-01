/*
 * The app's entry point on iOS, copied from KaraokeMachine's ports/machine/ios/KaraokeMachine/main.m.
 *
 * **Objective-C and a plain `main`**: SDL owns `UIApplicationMain`. `SDL_RunApp` calls it with
 * SDL's own delegate, which makes the window, the Metal layer and the event pump the app draws
 * through. So this file does three things before handing over:
 *
 *   1. Names the two folders the container gives the app, and creates them.
 *   2. Sets the audio session, which cpal's CoreAudio backend does not do.
 *   3. Calls pm_machine_configure, hands down how to show Bluetooth MIDI pairing and the package
 *      picker, and says whether a store installed this copy, then SDL_RunApp, which does not return.
 *
 * SDL's headers are not reachable from this target (SDL is compiled into libpm_machine_ios.a), so
 * the one function needed from it is declared here. It is public SDL 3 API.
 */

#import <UIKit/UIKit.h>
#import <objc/runtime.h>
#import <AVFoundation/AVFoundation.h>
#import <CoreAudioKit/CoreAudioKit.h>
#import <UniformTypeIdentifiers/UniformTypeIdentifiers.h>

#import "pm_machine.h"

/* SDL's own, declared rather than included: see the header comment. */
typedef int (*pm_sdl_main_func)(int argc, char *argv[]);
extern int SDL_RunApp(int argc, char *argv[], pm_sdl_main_func mainFunction, void *reserved);

/* The folder, created if it is not there; nil when it cannot be made, which pm_machine_configure
 * treats as not given. */
static NSString *pm_ensure(NSString *path) {
    NSError *error = nil;
    BOOL made = [[NSFileManager defaultManager] createDirectoryAtPath:path
                                          withIntermediateDirectories:YES
                                                           attributes:nil
                                                                error:&error];
    if (!made) {
        NSLog(@"pianomachine: could not create %@: %@", path, error);
        return nil;
    }
    return path;
}

/* Keeps a folder out of iCloud's and the computer's backups. Apple asks it of what an app can download
 * again, and the sound bank is some 240 MB of the person's iCloud storage. */
static void pm_leave_out_of_backup(NSString *path) {
    if (path == nil) {
        return;
    }
    NSError *error = nil;
    NSURL *folder = [NSURL fileURLWithPath:path isDirectory:YES];
    if (![folder setResourceValue:@YES forKey:NSURLIsExcludedFromBackupKey error:&error]) {
        NSLog(@"pianomachine: could not leave %@ out of the backup: %@", path, error);
    }
}

/* Application Support/PianoMachine: settings and the downloaded bank, backed up (without the bank, in
 * `soundfonts`) and not shown to the person. The system does not make the app's own subfolder. */
static NSString *pm_support_dir(void) {
    NSArray<NSString *> *roots = NSSearchPathForDirectoriesInDomains(
        NSApplicationSupportDirectory, NSUserDomainMask, YES);
    if (roots.count == 0) {
        return nil;
    }
    NSString *support =
        pm_ensure([roots.firstObject stringByAppendingPathComponent:@"PianoMachine"]);
    pm_leave_out_of_backup(pm_ensure([support stringByAppendingPathComponent:@"soundfonts"]));
    return support;
}

/* Documents, which UIFileSharingEnabled shows in the Files app. The Rust side appends `packages`
 * itself; it is created here so the folder to copy a package into is there before anyone looks. */
static NSString *pm_documents_dir(void) {
    NSArray<NSString *> *roots = NSSearchPathForDirectoriesInDomains(
        NSDocumentDirectory, NSUserDomainMask, YES);
    if (roots.count == 0) {
        return nil;
    }
    NSString *documents = roots.firstObject;
    pm_ensure([documents stringByAppendingPathComponent:@"packages"]);
    return documents;
}

/*
 * Playback, and active.
 *
 * **cpal's CoreAudio backend sets no session**, and the default one, `soloAmbient`, is silenced by
 * the ringer switch: the app would play nothing while every log line says the audio started.
 * No background mode beside it: the app plays nothing off the screen. A failure is logged and not
 * fatal, since the screen still works without sound.
 */
static void pm_configure_audio_session(void) {
    AVAudioSession *session = [AVAudioSession sharedInstance];
    NSError *error = nil;
    if (![session setCategory:AVAudioSessionCategoryPlayback error:&error]) {
        NSLog(@"pianomachine: could not set the audio category: %@", error);
        return;
    }
    if (![session setActive:YES error:&error]) {
        NSLog(@"pianomachine: could not activate the audio session: %@", error);
    }
}

/* Dismisses the pairing sheet: the target of its Done button. */
@interface PMPairingDone : NSObject
@property(nonatomic, weak) UIViewController *sheet;
- (void)done;
@end

@implementation PMPairingDone
- (void)done {
    [self.sheet dismissViewControllerAnimated:YES completion:nil];
}
@end

/* The view controller on top: SDL's, or whatever it presents. */
static UIViewController *pm_top_view_controller(void) {
    UIWindow *window = nil;
    for (UIScene *scene in UIApplication.sharedApplication.connectedScenes) {
        if (![scene isKindOfClass:[UIWindowScene class]]) {
            continue;
        }
        for (UIWindow *candidate in ((UIWindowScene *)scene).windows) {
            if (candidate.isKeyWindow || window == nil) {
                window = candidate;
            }
        }
    }
    UIViewController *top = window.rootViewController;
    while (top.presentedViewController != nil) {
        top = top.presentedViewController;
    }
    return top;
}

/*
 * Shows Apple's Bluetooth MIDI pairing, CABTMIDICentralViewController, in a sheet with a Done
 * button. A device paired there is a CoreMIDI port, which the app's MIDI lists read afresh.
 *
 * Called by the app's Settings panel, on SDL's thread, which on iOS is the main thread; it is
 * queued on the main queue all the same, so the sheet never appears in the middle of a frame.
 */
static void pm_show_bluetooth_pairing(void) {
    dispatch_async(dispatch_get_main_queue(), ^{
        UIViewController *top = pm_top_view_controller();
        if (top == nil) {
            NSLog(@"pianomachine: no view controller to show Bluetooth pairing over");
            return;
        }
        CABTMIDICentralViewController *central = [[CABTMIDICentralViewController alloc] init];
        UINavigationController *sheet =
            [[UINavigationController alloc] initWithRootViewController:central];
        sheet.modalPresentationStyle = UIModalPresentationFormSheet;
        /* The target is held by the sheet's associated object, as a bar button item keeps only a
         * weak reference to its target. */
        PMPairingDone *done = [[PMPairingDone alloc] init];
        done.sheet = sheet;
        objc_setAssociatedObject(sheet, @selector(done), done, OBJC_ASSOCIATION_RETAIN_NONATOMIC);
        central.navigationItem.rightBarButtonItem =
            [[UIBarButtonItem alloc] initWithBarButtonSystemItem:UIBarButtonSystemItemDone
                                                          target:done
                                                          action:@selector(done)];
        [top presentViewController:sheet animated:YES completion:nil];
    });
}

/* The package type project.yml exports, so the picker offers only packages. */
static NSString *const PMPackageType = @"com.rrgmc.pianomachine.pmpkg";

/* Hands each file the picker gives to pm_machine_open_package. */
@interface PMPackagePicked : NSObject <UIDocumentPickerDelegate>
@end

@implementation PMPackagePicked
- (void)documentPicker:(UIDocumentPickerViewController *)controller
    didPickDocumentsAtURLs:(NSArray<NSURL *> *)urls {
    for (NSURL *url in urls) {
        if (url.isFileURL) {
            pm_machine_open_package(url.fileSystemRepresentation);
        }
    }
}
@end

/*
 * Shows the system's document picker on packages, copied from KaraokeMachine's KMPhoneShell
 * choosePackage. It reaches every file provider the device has: On My iPad, iCloud Drive, and
 * Google Drive, Dropbox, OneDrive and the rest once their apps are installed.
 *
 * Each file chosen goes to pm_machine_open_package, and the app adds it as it adds a dropped file,
 * by copying it into its packages folder. A copy is asked for (asCopy), because the original can
 * sit in a provider that grants access only while it is held open.
 *
 * Called by the song list's Install, on SDL's thread, which on iOS is the main thread; queued on
 * the main queue all the same, as the pairing sheet is.
 */
static void pm_show_package_picker(void) {
    dispatch_async(dispatch_get_main_queue(), ^{
        UIViewController *top = pm_top_view_controller();
        if (top == nil) {
            NSLog(@"pianomachine: no view controller to show the package picker over");
            return;
        }
        UTType *type = [UTType typeWithIdentifier:PMPackageType];
        if (type == nil) {
            NSLog(@"pianomachine: the system does not know %@, so no picker opens", PMPackageType);
            return;
        }
        UIDocumentPickerViewController *picker =
            [[UIDocumentPickerViewController alloc] initForOpeningContentTypes:@[ type ]
                                                                        asCopy:YES];
        /* The delegate is held by the picker's associated object, as the picker keeps only a weak
         * reference to it. */
        PMPackagePicked *picked = [[PMPackagePicked alloc] init];
        objc_setAssociatedObject(picker, @selector(documentPicker:didPickDocumentsAtURLs:), picked,
                                 OBJC_ASSOCIATION_RETAIN_NONATOMIC);
        picker.delegate = picked;
        picker.allowsMultipleSelection = YES;
        [top presentViewController:picker animated:YES completion:nil];
    });
}

/*
 * Whether the App Store or TestFlight installed this copy, as KaraokeMachine's km_from_store.
 *
 * iOS has no question for it, and the bundle has the answer: a copy somebody signed and sideloaded
 * carries the provisioning profile it was signed with, and a store's copy carries none. The simulator
 * installs without one too, so it is never a store.
 */
static BOOL pm_from_store(void) {
#if TARGET_OS_SIMULATOR
    return NO;
#else
    return [[NSBundle mainBundle] pathForResource:@"embedded" ofType:@"mobileprovision"] == nil;
#endif
}

int main(int argc, char *argv[]) {
    @autoreleasepool {
        NSString *support = pm_support_dir();
        NSString *documents = pm_documents_dir();
        pm_configure_audio_session();
        /* fileSystemRepresentation, not UTF8String: the encoding the Rust side opens it with. */
        pm_machine_configure(support.fileSystemRepresentation,
                             documents.fileSystemRepresentation);
        pm_machine_set_bluetooth_pairing(pm_show_bluetooth_pairing);
        pm_machine_set_package_picker(pm_show_package_picker);
        if (pm_from_store()) {
            pm_machine_installed_by_store();
        }
    }
    /* Outside the pool: this does not return, so nothing held by it would be drained. */
    return SDL_RunApp(argc, argv, SDL_main, NULL);
}
