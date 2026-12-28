// Linux-only CLAP integration test. Use a disposable Xvfb display.
#include <clap/clap.h>
#include <clap/ext/gui.h>
#include <X11/Xlib.h>
#include <cassert>
#include <atomic>
#include <cstdio>
#include <cstring>
#include <dlfcn.h>
#include <unistd.h>

static Display *display;
static Window parent,child;
static const clap_plugin_t *plugin;
static const clap_plugin_gui_t *gui;
static std::atomic<bool> pending{};
static bool accept;
static int requests;

static void ignore(const clap_host_t *) {}
static bool decline(const clap_host_t *) { return false; }
static bool resize(const clap_host_t *, uint32_t w, uint32_t h) {
    uint32_t x,y;
    assert(gui->get_size(plugin,&x,&y) && w==x && h==y);
    ++requests;
    if (accept) XResizeWindow(display,parent,w,h);
    XFlush(display);
    printf("Requested %u x %u, accepted %d\n",w,h,accept);
    return accept;
}
static const void *extension(const clap_host_t *,const char *name) {
    static const clap_host_gui_t host_gui{ignore,resize,decline,decline,[](const clap_host_t *,bool){}};
    return !strcmp(name,CLAP_EXT_GUI) ? &host_gui : nullptr;
}
static void pump(int ms) {
    for (int i=0;i<ms;i+=5) {
        if (pending.exchange(false)) plugin->on_main_thread(plugin);
        XSync(display,False);
        usleep(5000);
    }
}
static void bounds(unsigned w, unsigned h) {
    uint32_t x,y;
    assert(gui->get_size(plugin,&x,&y) && w==x && h==y);
    Window root,p,*children=nullptr;
    unsigned count;
    assert(XQueryTree(display,parent,&root,&p,&children,&count) && count==1);
    XWindowAttributes attrs{};
    assert(XGetWindowAttributes(display,children[0],&attrs));
    printf("Child %d x %d, expected %u x %u\n",attrs.width,attrs.height,w,h);
    assert(unsigned(attrs.width)==w && unsigned(attrs.height)==h);
    assert(attrs.map_state==IsViewable);
    child=children[0];
    XFree(children);
}
static void open_editor(unsigned w, unsigned h) {
    assert(gui->is_api_supported(plugin,CLAP_WINDOW_API_X11,false));
    assert(gui->create(plugin,CLAP_WINDOW_API_X11,false));
    clap_window_t embedding{};
    embedding.api=CLAP_WINDOW_API_X11;
    embedding.x11=parent;
    assert(gui->set_parent(plugin,&embedding));
    assert(gui->show(plugin));
    pump(800);
    bounds(w,h);
}
// Send to the plug-in child only. No system input injection or pointer warping.
static void click(int x,int y,int dy=0) {
    XEvent event{};
    event.xmotion.display=display;
    event.xmotion.window=child;
    event.xmotion.root=DefaultRootWindow(display);
    event.xmotion.same_screen=True;
    event.xmotion.x=event.xmotion.x_root=x;
    event.xmotion.y=event.xmotion.y_root=y;
    event.type=MotionNotify;
    assert(XSendEvent(display,child,False,PointerMotionMask,&event));
    pump(60);
    event.type=ButtonPress;
    event.xbutton.button=Button1;
    assert(XSendEvent(display,child,False,ButtonPressMask,&event));
    pump(50);
    if (dy) {
        event.type=MotionNotify;
        event.xmotion.state=Button1Mask;
        event.xmotion.y=event.xmotion.y_root=y+dy;
        assert(XSendEvent(display,child,False,PointerMotionMask,&event));
        pump(100);
    }
    event.type=ButtonRelease;
    event.xbutton.state=Button1Mask;
    assert(XSendEvent(display,child,False,ButtonReleaseMask,&event));
    pump(150);
}
static void close_editor() {
    assert(gui->hide(plugin));
    pump(100);
    gui->destroy(plugin);
    pump(100);
}
int main(int argc, char **argv) {
    assert(argc==2);
    setbuf(stdout,nullptr);
    display=XOpenDisplay(nullptr);
    assert(display);
    parent=XCreateSimpleWindow(display,DefaultRootWindow(display),0,0,768,700,0,0,0);
    XMapWindow(display,parent);
    XFlush(display);
    auto lib=dlopen(argv[1],RTLD_NOW|RTLD_LOCAL);
    if(!lib) return fprintf(stderr,"%s\n",dlerror()),1;
    const auto entry=static_cast<const clap_plugin_entry_t *>(dlsym(lib,"clap_entry"));
    assert(entry && entry->init(argv[1]));
    const auto factory=static_cast<const clap_plugin_factory_t *>(entry->get_factory(CLAP_PLUGIN_FACTORY_ID));
    const clap_host_t host{CLAP_VERSION,nullptr,"Window test","Openata","","1",extension,
        ignore,ignore,[](const clap_host_t *){pending=true;}};
    plugin=factory->create_plugin(factory,&host,"org.openata.fx-stack");
    assert(plugin && plugin->init(plugin));
    gui=static_cast<const clap_plugin_gui_t *>(plugin->get_extension(plugin,CLAP_EXT_GUI));
    assert(gui);
    open_editor(768,700);
    const auto params=static_cast<const clap_plugin_params_t *>(plugin->get_extension(plugin,CLAP_EXT_PARAMS));
    auto value=[&](clap_id id) {
        double x;
        assert(params && params->get_value(plugin,id,&x));
        return x;
    };
    double a=value(1000),b=value(1010);
    click(573,94,-27);
    printf("Wet A %f -> %f, B %f -> %f\n",a,value(1000),b,value(1010));
    assert(value(1000)>a && value(1010)==b);
    click(624,24);
    click(500,101);
    assert(requests==1);
    bounds(768,700);
    accept=true;
    click(624,24);
    click(500,101);
    assert(requests==2);
    bounds(1060,884);
    close_editor();
    open_editor(1060,884);
    close_editor();
    plugin->destroy(plugin);
    entry->deinit();
    dlclose(lib);
    XDestroyWindow(display,parent);
    XCloseDisplay(display);
    puts("Packaged editor embedded, closed and reopened.");
}
