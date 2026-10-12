#include "mpvvideoitem.h"

#include <QtGui/QImage>
#include <QtGui/QOpenGLContext>
#include <QtGui/QOpenGLFunctions>
#include <QtOpenGL/QOpenGLFramebufferObject>
#include <QtQml/qqml.h>
#include <QtQuick/QQuickWindow>
#include <clocale>
#include <mpv/client.h>
#include <mpv/render_gl.h>

namespace {

void *getProcAddress(void *, const char *name)
{
    QOpenGLContext *ctx = QOpenGLContext::currentContext();
    return ctx ? reinterpret_cast<void *>(ctx->getProcAddress(QByteArray(name))) : nullptr;
}

void onUpdate(void *item)
{
    // Called from an mpv thread: hop to the GUI thread before touching the item.
    QMetaObject::invokeMethod(static_cast<MpvVideoItem *>(item), &MpvVideoItem::frameReady,
                              Qt::QueuedConnection);
}

class MpvRenderer : public QQuickFramebufferObject::Renderer
{
public:
    explicit MpvRenderer(const MpvVideoItem *item) : m_item(item) {}

    ~MpvRenderer() override
    {
        if (m_ctx)
            mpv_render_context_free(m_ctx);
    }

    void render() override
    {
        // The mpv handle may arrive after the first frame, so create lazily.
        if (!m_ctx && !createContext())
            return;
        QOpenGLFramebufferObject *fbo = framebufferObject();
        mpv_opengl_fbo target{static_cast<int>(fbo->handle()), fbo->width(), fbo->height(), 0};
        int flip = 0;
        mpv_render_param params[] = {
            {MPV_RENDER_PARAM_OPENGL_FBO, &target},
            {MPV_RENDER_PARAM_FLIP_Y, &flip},
            {MPV_RENDER_PARAM_INVALID, nullptr},
        };
        m_item->window()->beginExternalCommands();
        // Qt's RHI may leave scissor/depth/stencil state enabled; mpv assumes defaults.
        QOpenGLFunctions *gl = QOpenGLContext::currentContext()->functions();
        gl->glDisable(GL_SCISSOR_TEST);
        gl->glDisable(GL_DEPTH_TEST);
        gl->glDisable(GL_STENCIL_TEST);
        gl->glDisable(GL_BLEND);
        mpv_render_context_render(m_ctx, params);
        m_item->window()->endExternalCommands();
        if (qEnvironmentVariableIsSet("VLC2_PROBE") && ++m_frames % 20 == 0) {
            QImage img = fbo->toImage();
            qWarning("probe frame %d pixel(100,100)=%08x", m_frames, img.pixel(100, 100));
        }
    }

private:
    bool createContext()
    {
        if (!m_item->mpv())
            return false;
        mpv_opengl_init_params gl{getProcAddress, nullptr};
        mpv_render_param params[] = {
            {MPV_RENDER_PARAM_API_TYPE, const_cast<char *>(MPV_RENDER_API_TYPE_OPENGL)},
            {MPV_RENDER_PARAM_OPENGL_INIT_PARAMS, &gl},
            {MPV_RENDER_PARAM_INVALID, nullptr},
        };
        if (mpv_render_context_create(&m_ctx, m_item->mpv(), params) < 0)
            return false;
        auto *item = const_cast<MpvVideoItem *>(m_item);
        mpv_render_context_set_update_callback(m_ctx, onUpdate, item);
        QMetaObject::invokeMethod(item, &MpvVideoItem::ready, Qt::QueuedConnection);
        return true;
    }

    const MpvVideoItem *m_item;
    mpv_render_context *m_ctx = nullptr;
    int m_frames = 0;
};

} // namespace

MpvVideoItem::MpvVideoItem(QQuickItem *parent) : QQuickFramebufferObject(parent)
{
    // QGuiApplication applies the user's locale; libmpv refuses to start unless LC_NUMERIC is "C".
    std::setlocale(LC_NUMERIC, "C");
    connect(this, &MpvVideoItem::frameReady, this, &QQuickItem::update);
}

void MpvVideoItem::setMpvHandle(qint64 handle)
{
    auto *mpv = reinterpret_cast<mpv_handle *>(handle);
    if (mpv == m_mpv)
        return;
    m_mpv = mpv;
    emit mpvHandleChanged();
    update();
}

QQuickFramebufferObject::Renderer *MpvVideoItem::createRenderer() const
{
    return new MpvRenderer(this);
}

extern "C" void vlc2_video_register()
{
    // mpv's render API is OpenGL-based; force the GL scene graph backend.
    QQuickWindow::setGraphicsApi(QSGRendererInterface::OpenGL);
    qmlRegisterType<MpvVideoItem>("Vlc2.Video", 1, 0, "MpvVideoItem");
}
