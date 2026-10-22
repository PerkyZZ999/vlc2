// VLC2 patch (D-050): the application object is a QApplication.
#include <QtCore/QByteArray>
#include <QtCore/QVector>
#include <QtWidgets/QApplication>

extern "C" QGuiApplication* qtbridge_new_widgets_application(int count, const char* const* values)
{
    // QApplication keeps references to argc and argv: they live as long as the process.
    static QVector<QByteArray> args;
    static QVector<char*> argv;
    static int argc = 0;
    for (int i = 0; i < count; ++i)
        args.append(QByteArray(values[i]));
    for (auto& arg : args)
        argv.append(arg.data());
    argv.append(nullptr);
    argc = count;
    return new QApplication(argc, argv.data());
}
