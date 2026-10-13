#pragma once
#include <QtQuick/QQuickFramebufferObject>

struct mpv_handle;

// Renders an mpv player (owned by Rust) into the Qt Quick scene graph.
class MpvVideoItem : public QQuickFramebufferObject
{
    Q_OBJECT
    // Raw mpv_handle* created by the Rust core, passed through QML as an integer.
    Q_PROPERTY(qint64 mpvHandle READ mpvHandle WRITE setMpvHandle NOTIFY mpvHandleChanged)

public:
    explicit MpvVideoItem(QQuickItem *parent = nullptr);
    Renderer *createRenderer() const override;

    qint64 mpvHandle() const { return reinterpret_cast<qint64>(m_mpv); }
    void setMpvHandle(qint64 handle);
    mpv_handle *mpv() const { return m_mpv; }

signals:
    void mpvHandleChanged();
    void frameReady();
    // Emitted once mpv's render context exists; load media only after this.
    void ready();

private:
    mpv_handle *m_mpv = nullptr;
};

extern "C" void vlc2_video_register_types();
extern "C" void vlc2_video_use_opengl();
