// GitHub #1312 plan 3.3: the on-screen windows of one process, read with
// CGWindowListCopyWindowInfo (no Apple events, so no Automation permission; window titles need
// Screen Recording permission and are empty without it).
//   osascript -l JavaScript tests/e2e/lib/macos_windows.js <pid>
// Prints {"screen":{x,y,width,height},"windows":[{title,owner,layer,bounds:{X,Y,Width,Height}}]}.
ObjC.import('CoreGraphics');
ObjC.import('AppKit');

function run(argv) {
  const pid = Number(argv[0]);
  const list = ObjC.castRefToObject($.CGWindowListCopyWindowInfo($.kCGWindowListOptionOnScreenOnly, $.kCGNullWindowID));
  const windows = [];
  for (let i = 0; i < list.count; i++) {
    const info = ObjC.deepUnwrap(list.objectAtIndex(i));
    if (info.kCGWindowOwnerPID !== pid) continue;
    windows.push({title: info.kCGWindowName || '', owner: info.kCGWindowOwnerName || '', layer: info.kCGWindowLayer, bounds: info.kCGWindowBounds});
  }
  const frame = $.NSScreen.mainScreen.frame;
  return JSON.stringify({screen: {x: frame.origin.x, y: frame.origin.y, width: frame.size.width, height: frame.size.height}, windows});
}
