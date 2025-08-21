import { Suspense, use } from "react";

const isMockingEnabled = process.env.NEXT_PUBLIC_API_MOCKING === "true";

if (isMockingEnabled && process.env.NEXT_RUNTIME === "nodejs") {
    const { server } = require("@/mocks/server");

    server.listen();
}

const mockingEnabledPromise =
    typeof window !== "undefined" && isMockingEnabled
        ? (async () => {
              const { worker } = await import("@/mocks/browser");
              const { handlers } = await import("@/mocks/handlers");

              await worker.start({
                  onUnhandledRequest(request, print) {
                      if (request.url.includes("_next")) return;
                      print.warning();
                  },
              });

              worker.use(...handlers);
              // eslint-disable-next-line no-console
              console.log("MSW Handlers:", worker.listHandlers());
          })()
        : Promise.resolve();

export default function MSWProvider({
    children,
}: Readonly<{
    children: React.ReactNode;
}>) {
    // If MSW is enabled, we need to wait for the worker to start,
    // so we wrap the children in a Suspense boundary until it's ready.
    return (
        <Suspense fallback={null}>
            <MSWProviderWrapper>{children}</MSWProviderWrapper>
        </Suspense>
    );
}

function MSWProviderWrapper({
    children,
}: Readonly<{
    children: React.ReactNode;
}>) {
    use(mockingEnabledPromise);

    return children;
}
