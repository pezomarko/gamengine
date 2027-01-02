# The reader of the filmed takes (take.sh beside this): MediaPipe finds the body, OpenCV the
# marks. Both are Apache 2.0. Pinned by digest and by version; built once by take.sh, which names
# the image by this file's own sum, so a changed line here is a new image.
FROM python@sha256:78387bc3881b8273120a12ebe6c1ab22b018ccc2c9adf565ae1ac9b536e184ea
RUN apt-get update \
 && apt-get install -y --no-install-recommends libgl1 libglib2.0-0 libxcb1 libgles2 libegl1 \
 && rm -rf /var/lib/apt/lists/*
RUN pip install --no-cache-dir mediapipe==1.5.0 numpy==2.5.5 opencv-contrib-python==5.1.0.95
