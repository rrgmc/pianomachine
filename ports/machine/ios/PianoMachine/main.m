/*
 * The app's entry point on iOS, copied from KaraokeMachine's ports/machine/ios/KaraokeMachine/main.m.
 *
 * **Objective-C and a plain `main`**: SDL owns `UIApplicationMain`. `SDL_RunApp` calls it with
 * SDL's own delegate, which makes the window, the Metal layer and the event pump the app draws
 * through. So this file does three things before handing over:
 *
 *   1. Names the two folders the container gives the app, and creates them.
 *   2. Sets the audio session, which cpal's CoreAudio backend does not do.
 *   3. Calls pm_machine_configure, then SDL_RunApp, which does not return.
 *
 * SDL's headers are not reachable from this target (SDL is compiled into libpm_machine_ios.a), so
 * the one function needed from it is declared here. It is public SDL 3 API.
 */

#import <UIKit/UIKit.h>
#import <AVFoundation/AVFoundation.h>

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

/* Application Support/PianoMachine: settings and the downloaded bank, backed up and not shown to
 * the person. The system does not make the app's own subfolder. */
static NSString *pm_support_dir(void) {
    NSArray<NSString *> *roots = NSSearchPathForDirectoriesInDomains(
        NSApplicationSupportDirectory, NSUserDomainMask, YES);
    if (roots.count == 0) {
        return nil;
    }
    return pm_ensure([roots.firstObject stringByAppendingPathComponent:@"PianoMachine"]);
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

int main(int argc, char *argv[]) {
    @autoreleasepool {
        NSString *support = pm_support_dir();
        NSString *documents = pm_documents_dir();
        pm_configure_audio_session();
        /* fileSystemRepresentation, not UTF8String: the encoding the Rust side opens it with. */
        pm_machine_configure(support.fileSystemRepresentation,
                             documents.fileSystemRepresentation);
    }
    /* Outside the pool: this does not return, so nothing held by it would be drained. */
    return SDL_RunApp(argc, argv, SDL_main, NULL);
}
