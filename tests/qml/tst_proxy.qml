import QtQuick
import QtTest
import "../../crates/vlc2-app/qml/Vlc2/Ui/settings/Proxy.js" as Proxy

// The HTTP proxy rows become mpv's `http-proxy`.
TestCase {
    name: "Proxy"

    function test_system_proxy_leaves_mpv_to_the_environment() {
        compare(Proxy.url("System proxy", "secret"), "")
        compare(Proxy.url("", "secret"), "")
    }

    function test_the_password_joins_the_named_user() {
        compare(Proxy.url("http://ann@proxy:3128", "p@ss word"), "http://ann:p%40ss%20word@proxy:3128")
    }

    function test_without_a_user_or_password_the_address_stays() {
        compare(Proxy.url("http://proxy:3128", "secret"), "http://proxy:3128")
        compare(Proxy.url("http://ann@proxy:3128", ""), "http://ann@proxy:3128")
        compare(Proxy.url("http://ann:old@proxy:3128", "new"), "http://ann:old@proxy:3128")
    }
}
